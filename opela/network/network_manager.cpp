#include "opela/network/network_manager.hpp"

#include <QDBusArgument>
#include <QDBusMetaType>
#include <QDBusVariant>
#include <optional>

using namespace Qt::StringLiterals;

namespace opela::network {

namespace {
constexpr QLatin1StringView Service{"org.freedesktop.NetworkManager"};
constexpr QLatin1StringView ObjectManagerPath{"/org/freedesktop"};
constexpr QLatin1StringView SettingsPath{"/org/freedesktop/NetworkManager/Settings"};
constexpr QLatin1StringView SettingsInterface{"org.freedesktop.NetworkManager.Settings"};
constexpr QLatin1StringView ObjectManagerInterface{"org.freedesktop.DBus.ObjectManager"};
constexpr QLatin1StringView PropertiesInterface{"org.freedesktop.DBus.Properties"};

constexpr int CallTimeoutMs = 5'000;
// Une action peut attendre une autorisation.
constexpr int ActionTimeoutMs = 60'000;

// Sections d'un profil qui peuvent contenir des mots de passe ou des clés.
constexpr QLatin1StringView SecretSections[] = {
    QLatin1StringView{"802-11-wireless-security"}, QLatin1StringView{"802-1x"},
    QLatin1StringView{"vpn"}, QLatin1StringView{"wireguard"}};

std::optional<QVariant> concrete(const QVariant& value);

std::optional<QVariantMap> concreteMap(const QVariantMap& map) {
  QVariantMap result;
  for (auto entry = map.cbegin(); entry != map.cend(); ++entry) {
    const auto value = concrete(entry.value());
    if (!value) return std::nullopt;
    result.insert(entry.key(), *value);
  }
  return result;
}

// QtDBus laisse les types composés sous forme de QDBusArgument, impossible à renvoyer tel quel :
// ils sont convertis en types Qt. Vide pour un type inconnu.
std::optional<QVariant> concrete(const QVariant& value) {
  if (value.metaType() != QMetaType::fromType<QDBusArgument>()) return value;
  const auto argument = value.value<QDBusArgument>();
  const QString signature = argument.currentSignature();
  if (signature == u"au"_s) return QVariant::fromValue(qdbus_cast<QList<uint>>(argument));
  if (signature == u"aau"_s) return QVariant::fromValue(qdbus_cast<QList<QList<uint>>>(argument));
  if (signature == u"aay"_s) return QVariant::fromValue(qdbus_cast<QByteArrayList>(argument));
  if (signature == u"a{ss}"_s) {
    return QVariant::fromValue(qdbus_cast<QMap<QString, QString>>(argument));
  }
  if (signature == u"a{sv}"_s) {
    const auto map = concreteMap(qdbus_cast<QVariantMap>(argument));
    if (!map) return std::nullopt;
    return QVariant{*map};
  }
  if (signature == u"aa{sv}"_s) {
    DataList list;
    for (const QVariantMap& item : qdbus_cast<DataList>(argument)) {
      const auto map = concreteMap(item);
      if (!map) return std::nullopt;
      list.append(*map);
    }
    return QVariant::fromValue(list);
  }
  return std::nullopt;
}

void registerTypes() {
  qDBusRegisterMetaType<Settings>();
  qDBusRegisterMetaType<Objects>();
  qDBusRegisterMetaType<DataList>();
  qDBusRegisterMetaType<QList<QList<uint>>>();
  qDBusRegisterMetaType<QByteArrayList>();
  qDBusRegisterMetaType<QMap<QString, QString>>();
}
}  // namespace

NetworkManager::NetworkManager(const QDBusConnection& bus, QObject* parent)
    : QObject{parent},
      m_bus{bus},
      m_watcher{Service, m_bus, QDBusServiceWatcher::WatchForOwnerChange} {
  registerTypes();
  // Chemin vide : les signaux de tous les objets de NetworkManager.
  m_bus.connect(Service, ObjectManagerPath, ObjectManagerInterface, u"InterfacesAdded"_s, this,
                SLOT(onInterfacesAdded(QDBusMessage)));
  m_bus.connect(Service, ObjectManagerPath, ObjectManagerInterface, u"InterfacesRemoved"_s, this,
                SLOT(onInterfacesRemoved(QDBusMessage)));
  m_bus.connect(Service, QString{}, PropertiesInterface, u"PropertiesChanged"_s, this,
                SLOT(onPropertiesChanged(QDBusMessage)));
  m_bus.connect(Service, QString{}, DeviceInterface, u"StateChanged"_s, this,
                SLOT(onDeviceStateChanged(QDBusMessage)));
  m_bus.connect(Service, QString{}, ActiveInterface, u"StateChanged"_s, this,
                SLOT(onActiveStateChanged(QDBusMessage)));
  m_bus.connect(Service, QString{}, ProfileInterface, u"Updated"_s, this,
                SLOT(onProfileUpdated(QDBusMessage)));
  connect(&m_watcher, &QDBusServiceWatcher::serviceOwnerChanged, this, &NetworkManager::changed);
}

// ---------------------------------------------------------------- Lecture

std::expected<Objects, QDBusError> NetworkManager::objects() const {
  const auto reply =
      call(request(ObjectManagerPath, ObjectManagerInterface, u"GetManagedObjects"_s));
  if (!reply) return std::unexpected(reply.error());
  if (reply->signature() != "a{oa{sa{sv}}}"_L1) {
    return std::unexpected(
        QDBusError{QDBusError::InvalidSignature, u"Réponse inattendue de NetworkManager"_s});
  }
  return qdbus_cast<Objects>(reply->arguments().constFirst());
}

std::expected<Settings, QDBusError> NetworkManager::settings(const QDBusObjectPath& profile) const {
  const auto reply = call(request(profile.path(), ProfileInterface, u"GetSettings"_s));
  if (!reply) return std::unexpected(reply.error());
  if (reply->signature() != "a{sa{sv}}"_L1) {
    return std::unexpected(
        QDBusError{QDBusError::InvalidSignature, u"Réponse inattendue de NetworkManager"_s});
  }
  Settings result = qdbus_cast<Settings>(reply->arguments().constFirst());
  for (auto section = result.begin(); section != result.end(); ++section) {
    // Anciennes formes, doublées par « address-data » et « route-data ».
    if (section.key() == u"ipv4"_s || section.key() == u"ipv6"_s) {
      section->remove(u"addresses"_s);
      section->remove(u"routes"_s);
    }
    for (auto entry = section->begin(); entry != section->end(); ++entry) {
      // Une valeur inconnue devient invalide : update() refusera de réécrire le profil.
      entry.value() = concrete(entry.value()).value_or(QVariant{});
    }
  }
  return result;
}

QString NetworkManager::permission(const QString& name) const {
  const auto reply = call(request(ManagerPath, ManagerInterface, u"GetPermissions"_s));
  if (!reply || reply->signature() != "a{ss}"_L1) return {};
  return qdbus_cast<QMap<QString, QString>>(reply->arguments().constFirst()).value(name);
}

// ---------------------------------------------------------------- Actions

std::expected<void, QDBusError> NetworkManager::setWirelessEnabled(bool enabled) {
  return call(request(ManagerPath, PropertiesInterface, u"Set"_s,
                      {QString{ManagerInterface}, u"WirelessEnabled"_s,
                       QVariant::fromValue(QDBusVariant{enabled})}))
      .transform([](const auto&) {});
}

QDBusPendingCall NetworkManager::setNetworkingEnabled(bool enabled) {
  return send(ManagerPath, ManagerInterface, u"Enable"_s, {enabled});
}

QDBusPendingCall NetworkManager::activate(const QDBusObjectPath& profile,
                                          const QDBusObjectPath& device,
                                          const QDBusObjectPath& specific) {
  return send(ManagerPath, ManagerInterface, u"ActivateConnection"_s,
              {QVariant::fromValue(profile), QVariant::fromValue(device),
               QVariant::fromValue(specific)});
}

QDBusPendingCall NetworkManager::addAndActivate(const Settings& settings,
                                                const QDBusObjectPath& device,
                                                const QDBusObjectPath& specific) {
  return send(ManagerPath, ManagerInterface, u"AddAndActivateConnection"_s,
              {QVariant::fromValue(settings), QVariant::fromValue(device),
               QVariant::fromValue(specific)});
}

QDBusPendingCall NetworkManager::add(const Settings& settings) {
  return send(SettingsPath, SettingsInterface, u"AddConnection"_s,
              {QVariant::fromValue(settings)});
}

std::expected<QDBusPendingCall, QDBusError> NetworkManager::update(const QDBusObjectPath& profile,
                                                                   Settings settings) {
  for (const QVariantMap& section : std::as_const(settings)) {
    for (const QVariant& value : section) {
      if (!value.isValid()) {
        return std::unexpected(QDBusError{
            QDBusError::NotSupported,
            u"Ce profil contient un réglage inconnu : modifiez-le avec nmcli."_s});
      }
    }
  }
  for (const QLatin1StringView name : SecretSections) {
    if (!settings.contains(name)) continue;
    const auto reply =
        call(request(profile.path(), ProfileInterface, u"GetSecrets"_s, {QString{name}}));
    if (!reply) {
      // Erreur aussi pour une section sans aucun secret enregistré : rien à conserver.
      if (reply.error().name().endsWith(u".NoSecrets"_s)) continue;
      return std::unexpected(reply.error());
    }
    const Settings secrets = qdbus_cast<Settings>(reply->arguments().constFirst());
    const QVariantMap stored = secrets.value(name);
    for (auto secret = stored.cbegin(); secret != stored.cend(); ++secret) {
      if (settings[name].contains(secret.key())) continue;
      const auto value = concrete(secret.value());
      if (!value) {
        return std::unexpected(
            QDBusError{QDBusError::NotSupported, u"Secret d'un type inconnu"_s});
      }
      settings[name].insert(secret.key(), *value);
    }
  }
  return send(profile.path(), ProfileInterface, u"Update"_s, {QVariant::fromValue(settings)});
}

QDBusPendingCall NetworkManager::remove(const QDBusObjectPath& profile) {
  return send(profile.path(), ProfileInterface, u"Delete"_s);
}

QDBusPendingCall NetworkManager::deactivate(const QDBusObjectPath& activeConnection) {
  return send(ManagerPath, ManagerInterface, u"DeactivateConnection"_s,
              {QVariant::fromValue(activeConnection)});
}

QDBusPendingCall NetworkManager::disconnectDevice(const QDBusObjectPath& device) {
  return send(device.path(), DeviceInterface, u"Disconnect"_s);
}

QDBusPendingCall NetworkManager::requestScan(const QDBusObjectPath& device) {
  return send(device.path(), WirelessInterface, u"RequestScan"_s, {QVariantMap{}});
}

// ---------------------------------------------------------------- Signaux

void NetworkManager::onInterfacesAdded(const QDBusMessage&) { emit changed(); }

void NetworkManager::onInterfacesRemoved(const QDBusMessage& message) {
  const QVariantList arguments = message.arguments();
  if (arguments.size() == 2 && arguments.at(1).toStringList().contains(ProfileInterface)) {
    emit profileChanged(arguments.at(0).value<QDBusObjectPath>());
  }
  emit changed();
}

void NetworkManager::onPropertiesChanged(const QDBusMessage&) { emit changed(); }

void NetworkManager::onDeviceStateChanged(const QDBusMessage& message) {
  const QVariantList arguments = message.arguments();
  if (arguments.size() != 3) return;
  emit deviceStateChanged(QDBusObjectPath{message.path()}, arguments.at(0).toUInt(),
                          arguments.at(2).toUInt());
}

void NetworkManager::onActiveStateChanged(const QDBusMessage& message) {
  const QVariantList arguments = message.arguments();
  if (arguments.size() != 2) return;
  emit activeStateChanged(QDBusObjectPath{message.path()}, arguments.at(0).toUInt(),
                          arguments.at(1).toUInt());
}

void NetworkManager::onProfileUpdated(const QDBusMessage& message) {
  emit profileChanged(QDBusObjectPath{message.path()});
  emit changed();
}

// ---------------------------------------------------------------- Interne

QDBusMessage NetworkManager::request(const QString& path, const QString& interface,
                                     const QString& method, const QVariantList& arguments) const {
  QDBusMessage message = QDBusMessage::createMethodCall(Service, path, interface, method);
  message.setArguments(arguments);
  // Service absent : erreur immédiate, sans attendre un démarrage à la demande.
  message.setAutoStartService(false);
  return message;
}

std::expected<QDBusMessage, QDBusError> NetworkManager::call(const QDBusMessage& message) const {
  const QDBusMessage reply = m_bus.call(message, QDBus::Block, CallTimeoutMs);
  if (reply.type() != QDBusMessage::ReplyMessage) {
    return std::unexpected(reply.type() == QDBusMessage::ErrorMessage ? QDBusError{reply}
                                                                      : m_bus.lastError());
  }
  return reply;
}

QDBusPendingCall NetworkManager::send(const QString& path, const QString& interface,
                                      const QString& method, const QVariantList& arguments) {
  QDBusMessage message = request(path, interface, method, arguments);
  message.setInteractiveAuthorizationAllowed(true);
  return m_bus.asyncCall(message, ActionTimeoutMs);
}

}  // namespace opela::network
