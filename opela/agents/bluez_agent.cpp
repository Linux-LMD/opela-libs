//
// Created by Yohann on 30/11/2026.
//

#include "bluez_agent.hpp"

#include <QtDBus/QDBusConnectionInterface>
#include <QtDBus/QDBusMetaType>
#include <QtDBus/QDBusPendingCallWatcher>
#include <QtDBus/QDBusReply>
#include <QtDBus/QDBusVariant>

using namespace Qt::StringLiterals;

namespace {
constexpr QLatin1StringView Service{"org.bluez"};
constexpr QLatin1StringView ManagerPath{"/org/bluez"};
constexpr QLatin1StringView ManagerInterface{"org.bluez.AgentManager1"};
constexpr QLatin1StringView AdapterInterface{"org.bluez.Adapter1"};
constexpr QLatin1StringView DeviceInterface{"org.bluez.Device1"};
constexpr QLatin1StringView BatteryInterface{"org.bluez.Battery1"};
constexpr QLatin1StringView ObjectManagerInterface{"org.freedesktop.DBus.ObjectManager"};
constexpr QLatin1StringView PropertiesInterface{"org.freedesktop.DBus.Properties"};
constexpr QLatin1StringView RejectedError{"org.bluez.Error.Rejected"};
constexpr QLatin1StringView CanceledError{"org.bluez.Error.Canceled"};

constexpr int CallTimeoutMs = 5'000;
// L'appairage attend l'utilisateur, ici et sur l'autre appareil.
constexpr int DeviceTimeoutMs = 90'000;

constexpr qsizetype MaxPinCodeLength = 16;
constexpr quint32 MaxPasskey = 999'999;

QString capabilityName(BluezAgent::Capability capability) {
  switch (capability) {
    case BluezAgent::Capability::DisplayOnly:
      return u"DisplayOnly"_s;
    case BluezAgent::Capability::DisplayYesNo:
      return u"DisplayYesNo"_s;
    case BluezAgent::Capability::KeyboardOnly:
      return u"KeyboardOnly"_s;
    case BluezAgent::Capability::NoInputNoOutput:
      return u"NoInputNoOutput"_s;
    case BluezAgent::Capability::KeyboardDisplay:
      break;
  }
  return u"KeyboardDisplay"_s;
}

BluetoothAdapter toAdapter(const QDBusObjectPath& path, const QVariantMap& properties) {
  return {.path = path,
          .address = properties.value(u"Address"_s).toString(),
          .name = properties.value(u"Alias"_s).toString(),
          .powered = properties.value(u"Powered"_s).toBool(),
          .discoverable = properties.value(u"Discoverable"_s).toBool(),
          .pairable = properties.value(u"Pairable"_s).toBool(),
          .discovering = properties.value(u"Discovering"_s).toBool(),};
}

BluetoothDevice toDevice(const QDBusObjectPath& path, const QVariantMap& properties) {
  BluetoothDevice device{.path = path,
                         .adapter = properties.value(u"Adapter"_s).value<QDBusObjectPath>(),
                         .address = properties.value(u"Address"_s).toString(),
                         .name = properties.value(u"Alias"_s).toString(),
                         .icon = properties.value(u"Icon"_s).toString(),
                         .paired = properties.value(u"Paired"_s).toBool(),
                         .trusted = properties.value(u"Trusted"_s).toBool(),
                         .blocked = properties.value(u"Blocked"_s).toBool(),
                         .connected = properties.value(u"Connected"_s).toBool(),
                         .rssi = std::nullopt,
                         .battery = std::nullopt,
                         .named = properties.contains(u"Name"_s),};
  if (const auto rssi = properties.constFind(u"RSSI"_s); rssi != properties.constEnd()) {
    device.rssi = rssi->value<qint16>();
  }
  return device;
}
}  // namespace

BluezAgent::BluezAgent(const QString& path, const QDBusConnection& bus, QObject* parent)
    : QObject{parent},
      m_bus{bus},
      m_path{path},
      m_watcher{Service, m_bus, QDBusServiceWatcher::WatchForUnregistration} {
  qDBusRegisterMetaType<BluezInterface>();
  qDBusRegisterMetaType<BluezObjects>();

  m_exported = m_bus.registerObject(m_path.path(), this, QDBusConnection::ExportScriptableSlots);
  if (!m_exported) {
    qWarning("opela : impossible d'exporter l'agent Bluetooth : %s",
             qUtf8Printable(m_bus.lastError().message()));
  }

  m_bus.connect(Service, u"/"_s, ObjectManagerInterface, u"InterfacesAdded"_s, this,
                SLOT(onInterfacesAdded(QDBusObjectPath, BluezInterface)));
  m_bus.connect(Service, u"/"_s, ObjectManagerInterface, u"InterfacesRemoved"_s, this,
                SLOT(onInterfacesRemoved(QDBusObjectPath, QStringList)));
  // Chemin vide : les propriétés de tous les objets de BlueZ.
  m_bus.connect(Service, QString{}, PropertiesInterface, u"PropertiesChanged"_s, this,
                SLOT(onPropertiesChanged(QString, QVariantMap, QStringList, QDBusMessage)));

  // Si BlueZ s'arrête, il oublie l'agent et la demande en cours.
  connect(&m_watcher, &QDBusServiceWatcher::serviceUnregistered, this, &BluezAgent::forget);
}

BluezAgent::~BluezAgent() {
  if (m_pending) {
    answer(m_pending->createErrorReply(CanceledError, u"Agent arrêté"_s));
  }
  if (m_registered) {
    // Sans conséquence en cas d'échec : BlueZ oublie l'agent à la fermeture de la connexion.
    static_cast<void>(callManager(u"UnregisterAgent"_s, {QVariant::fromValue(m_path)}));
  }
  if (m_exported) {
    m_bus.unregisterObject(m_path.path());
  }
}

std::expected<void, QDBusError> BluezAgent::registerAgent(Capability capability) {
  if (!m_exported) {
    return std::unexpected(
        QDBusError{QDBusError::Failed, u"L'agent n'est pas exporté sur le bus"_s});
  }
  if (!m_registered) {
    const auto registered =
        callManager(u"RegisterAgent"_s, {QVariant::fromValue(m_path), capabilityName(capability)});
    if (!registered) {
      return registered;
    }
    m_registered = true;
  }
  return callManager(u"RequestDefaultAgent"_s, {QVariant::fromValue(m_path)});
}

// ---------------------------------------------------------------- Informations

std::expected<BluezObjects, QDBusError> BluezAgent::managedObjects() const {
  const auto reply = call(u"/"_s, ObjectManagerInterface, u"GetManagedObjects"_s);
  if (!reply) {
    return std::unexpected(reply.error());
  }
  if (reply->signature() != "a{oa{sa{sv}}}"_L1) {
    return std::unexpected(
        QDBusError{QDBusError::InvalidSignature, u"Réponse inattendue de BlueZ"_s});
  }
  return qdbus_cast<BluezObjects>(reply->arguments().constFirst());
}

std::expected<QList<BluetoothAdapter>, QDBusError> BluezAgent::adapters() const {
  return managedObjects().transform([](const BluezObjects& objects) {
    QList<BluetoothAdapter> found;
    for (auto object = objects.cbegin(); object != objects.cend(); ++object) {
      const auto properties = object->constFind(AdapterInterface);
      if (properties != object->constEnd()) {
        found.append(toAdapter(object.key(), *properties));
      }
    }
    return found;
  });
}

std::expected<QList<BluetoothDevice>, QDBusError> BluezAgent::devices() const {
  return managedObjects().transform([](const BluezObjects& objects) {
    QList<BluetoothDevice> found;
    for (auto object = objects.cbegin(); object != objects.cend(); ++object) {
      const auto properties = object->constFind(DeviceInterface);
      if (properties != object->constEnd()) {
        BluetoothDevice device = toDevice(object.key(), *properties);
        const QVariantMap battery = object->value(BatteryInterface);
        if (const auto level = battery.constFind(u"Percentage"_s); level != battery.constEnd()) {
          device.battery = level->value<quint8>();
        }
        found.append(device);
      }
    }
    return found;
  });
}

// ---------------------------------------------------------------- Adaptateur et appareils

std::expected<void, QDBusError> BluezAgent::setPowered(const QDBusObjectPath& adapter,
                                                       bool powered) {
  return writeProperty(adapter, AdapterInterface, u"Powered"_s, powered);
}

std::expected<void, QDBusError> BluezAgent::setPairable(const QDBusObjectPath& adapter,
                                                        bool pairable) {
  return writeProperty(adapter, AdapterInterface, u"Pairable"_s, pairable);
}

std::expected<void, QDBusError> BluezAgent::setDiscoverable(const QDBusObjectPath& adapter,
                                                            bool discoverable,
                                                            quint32 timeoutSeconds) {
  if (discoverable) {
    const auto timeout = writeProperty(adapter, AdapterInterface, u"DiscoverableTimeout"_s,
                                       QVariant::fromValue(timeoutSeconds));
    if (!timeout) {
      return timeout;
    }
  }
  return writeProperty(adapter, AdapterInterface, u"Discoverable"_s, discoverable);
}

std::expected<void, QDBusError> BluezAgent::startDiscovery(const QDBusObjectPath& adapter) const {
  return call(adapter.path(), AdapterInterface, u"StartDiscovery"_s).transform([](const auto&) {});
}

std::expected<void, QDBusError> BluezAgent::stopDiscovery(const QDBusObjectPath& adapter) const {
  return call(adapter.path(), AdapterInterface, u"StopDiscovery"_s).transform([](const auto&) {});
}

void BluezAgent::pair(const QDBusObjectPath& device) { callDeviceAsync(device, u"Pair"_s); }

void BluezAgent::connectDevice(const QDBusObjectPath& device) {
  callDeviceAsync(device, u"Connect"_s);
}

void BluezAgent::disconnectDevice(const QDBusObjectPath& device) {
  callDeviceAsync(device, u"Disconnect"_s);
}

std::expected<void, QDBusError> BluezAgent::cancelPairing(const QDBusObjectPath& device) const {
  return call(device.path(), DeviceInterface, u"CancelPairing"_s).transform([](const auto&) {});
}

std::expected<void, QDBusError> BluezAgent::setTrusted(const QDBusObjectPath& device,
                                                       bool trusted) {
  return writeProperty(device, DeviceInterface, u"Trusted"_s, trusted);
}

std::expected<void, QDBusError> BluezAgent::removeDevice(const QDBusObjectPath& adapter,
                                                         const QDBusObjectPath& device) {
  return call(adapter.path(), AdapterInterface, u"RemoveDevice"_s, {QVariant::fromValue(device)})
      .transform([](const auto&) {});
}

// ---------------------------------------------------------------- Réponses de l'utilisateur

bool BluezAgent::confirm() {
  if (!awaits("RequestConfirmation"_L1) && !awaits("RequestAuthorization"_L1) &&
      !awaits("AuthorizeService"_L1)) {
    return false;
  }
  answer(m_pending->createReply());
  return true;
}

bool BluezAgent::providePinCode(const QString& pinCode) {
  if (!awaits("RequestPinCode"_L1) || pinCode.isEmpty() || pinCode.size() > MaxPinCodeLength) {
    return false;
  }
  answer(m_pending->createReply(pinCode));
  return true;
}

bool BluezAgent::providePasskey(quint32 passkey) {
  if (!awaits("RequestPasskey"_L1) || passkey > MaxPasskey) {
    return false;
  }
  answer(m_pending->createReply(QVariant::fromValue(passkey)));
  return true;
}

bool BluezAgent::reject() {
  if (!m_pending) {
    return false;
  }
  answer(m_pending->createErrorReply(RejectedError, u"Refusé par l'utilisateur"_s));
  return true;
}

// ---------------------------------------------------------------- org.bluez.Agent1
// Les valeurs retournées ici sont ignorées : la réponse est différée (hold) puis envoyée par
// answer.

void BluezAgent::Release() {
  if (calledByBluez()) {
    forget();
  }
}

QString BluezAgent::RequestPinCode(const QDBusObjectPath& device) {
  if (calledByBluez()) {
    hold();
    emit pinCodeRequested(device);
  }
  return {};
}

void BluezAgent::DisplayPinCode(const QDBusObjectPath& device, const QString& pinCode) {
  if (calledByBluez()) {
    emit pinCodeDisplayed(device, pinCode);
  }
}

uint BluezAgent::RequestPasskey(const QDBusObjectPath& device) {
  if (calledByBluez()) {
    hold();
    emit passkeyRequested(device);
  }
  return 0;
}

void BluezAgent::DisplayPasskey(const QDBusObjectPath& device, uint passkey, ushort entered) {
  if (calledByBluez()) {
    emit passkeyDisplayed(device, passkey, entered);
  }
}

void BluezAgent::RequestConfirmation(const QDBusObjectPath& device, uint passkey) {
  if (calledByBluez()) {
    hold();
    emit confirmationRequested(device, passkey);
  }
}

void BluezAgent::RequestAuthorization(const QDBusObjectPath& device) {
  if (calledByBluez()) {
    hold();
    emit authorizationRequested(device);
  }
}

void BluezAgent::AuthorizeService(const QDBusObjectPath& device, const QString& uuid) {
  if (calledByBluez()) {
    hold();
    emit serviceAuthorizationRequested(device, uuid);
  }
}

void BluezAgent::Cancel() {
  if (!calledByBluez()) {
    return;
  }
  if (m_pending) {
    answer(m_pending->createErrorReply(CanceledError, u"Demande annulée"_s));
  }
  emit requestCanceled();
}

// ---------------------------------------------------------------- Signaux de BlueZ

void BluezAgent::onInterfacesAdded(const QDBusObjectPath& object,
                                   const BluezInterface& interfaces) {
  if (interfaces.contains(AdapterInterface)) {
    emit adapterChanged(object);
  }
  if (interfaces.contains(DeviceInterface) || interfaces.contains(BatteryInterface)) {
    emit deviceChanged(object);
  }
}

void BluezAgent::onInterfacesRemoved(const QDBusObjectPath& object, const QStringList& interfaces) {
  if (interfaces.contains(AdapterInterface)) {
    emit adapterRemoved(object);
  }
  if (interfaces.contains(DeviceInterface)) {
    emit deviceRemoved(object);
  } else if (interfaces.contains(BatteryInterface)) {
    emit deviceChanged(object);
  }
}

void BluezAgent::onPropertiesChanged(const QString& interface, const QVariantMap& /*changed*/,
                                     const QStringList& /*invalidated*/,
                                     const QDBusMessage& message) {
  if (interface == AdapterInterface) {
    emit adapterChanged(QDBusObjectPath{message.path()});
  } else if (interface == DeviceInterface || interface == BatteryInterface) {
    emit deviceChanged(QDBusObjectPath{message.path()});
  }
}

// ---------------------------------------------------------------- Interne

// N'importe quel programme du bus peut appeler l'agent : seul BlueZ est écouté.
bool BluezAgent::calledByBluez() {
  if (!calledFromDBus()) {
    return false;
  }
  if (auto* daemon = m_bus.interface()) {
    const QDBusReply<QString> owner = daemon->serviceOwner(Service);
    if (owner.isValid() && owner.value() == message().service()) {
      return true;
    }
  }
  sendErrorReply(RejectedError, u"Réservé à BlueZ"_s);
  return false;
}

bool BluezAgent::awaits(QLatin1StringView method) const {
  return m_pending && m_pending->member() == method;
}

// Met l'appel en cours de côté : la réponse partira quand l'utilisateur aura choisi.
void BluezAgent::hold() {
  if (m_pending) {
    answer(m_pending->createErrorReply(CanceledError, u"Remplacée par une autre demande"_s));
  }
  setDelayedReply(true);
  m_pending = message();
}

void BluezAgent::answer(const QDBusMessage& reply) {
  if (!m_bus.send(reply)) {
    qWarning("opela : réponse à BlueZ non envoyée : %s",
             qUtf8Printable(m_bus.lastError().message()));
  }
  m_pending.reset();
}

void BluezAgent::forget() {
  m_registered = false;
  if (m_pending) {
    answer(m_pending->createErrorReply(CanceledError, u"Agent libéré"_s));
    emit requestCanceled();
  }
  emit released();
}

std::expected<QDBusMessage, QDBusError> BluezAgent::call(const QString& path,
                                                         const QString& interface,
                                                         const QString& method,
                                                         const QVariantList& arguments) const {
  QDBusMessage request = QDBusMessage::createMethodCall(Service, path, interface, method);
  request.setArguments(arguments);
  // Sans adaptateur, BlueZ ne démarre pas : demander à D-Bus de le lancer bloquerait l'appelant
  // jusqu'au délai. Service absent : erreur immédiate.
  request.setAutoStartService(false);
  const QDBusMessage reply = m_bus.call(request, QDBus::Block, CallTimeoutMs);
  if (reply.type() != QDBusMessage::ReplyMessage) {
    // Pas de réponse d'erreur (connexion fermée) : l'erreur est celle de la connexion.
    return std::unexpected(reply.type() == QDBusMessage::ErrorMessage ? QDBusError{reply}
                                                                      : m_bus.lastError());
  }
  return reply;
}

std::expected<void, QDBusError> BluezAgent::callManager(const QString& method,
                                                        const QVariantList& arguments) {
  return call(ManagerPath, ManagerInterface, method, arguments).transform([](const auto&) {});
}

std::expected<void, QDBusError> BluezAgent::writeProperty(const QDBusObjectPath& object,
                                                          const QString& interface,
                                                          const QString& name,
                                                          const QVariant& value) {
  return call(object.path(), PropertiesInterface, u"Set"_s,
              {interface, name, QVariant::fromValue(QDBusVariant{value})})
      .transform([](const auto&) {});
}

void BluezAgent::callDeviceAsync(const QDBusObjectPath& device, const QString& method) {
  const QDBusMessage request =
      QDBusMessage::createMethodCall(Service, device.path(), DeviceInterface, method);
  auto* watcher = new QDBusPendingCallWatcher(m_bus.asyncCall(request, DeviceTimeoutMs), this);
  connect(watcher, &QDBusPendingCallWatcher::finished, this,
          [this, device, method](QDBusPendingCallWatcher* finished) {
            finished->deleteLater();
            emit operationFinished(device, method, finished->error());
          });
}
