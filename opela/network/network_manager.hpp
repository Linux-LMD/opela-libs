#pragma once

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QDBusPendingCall>
#include <QDBusServiceWatcher>
#include <QList>
#include <QMap>
#include <QObject>
#include <QString>
#include <QVariantMap>
#include <expected>

namespace opela::network {

// Profil de connexion, ou propriétés d'un objet par interface : a{sa{sv}}.
using Settings = QMap<QString, QVariantMap>;
// Réponse de ObjectManager.GetManagedObjects : a{oa{sa{sv}}}.
using Objects = QMap<QDBusObjectPath, Settings>;
// Listes d'adresses et de routes d'un profil ou d'une configuration IP : aa{sv}.
using DataList = QList<QVariantMap>;

inline constexpr QLatin1StringView ManagerPath{"/org/freedesktop/NetworkManager"};
inline constexpr QLatin1StringView ManagerInterface{"org.freedesktop.NetworkManager"};
inline constexpr QLatin1StringView DeviceInterface{"org.freedesktop.NetworkManager.Device"};
inline constexpr QLatin1StringView WiredInterface{"org.freedesktop.NetworkManager.Device.Wired"};
inline constexpr QLatin1StringView VethInterface{"org.freedesktop.NetworkManager.Device.Veth"};
inline constexpr QLatin1StringView WirelessInterface{
    "org.freedesktop.NetworkManager.Device.Wireless"};
inline constexpr QLatin1StringView AccessPointInterface{
    "org.freedesktop.NetworkManager.AccessPoint"};
inline constexpr QLatin1StringView ActiveInterface{
    "org.freedesktop.NetworkManager.Connection.Active"};
inline constexpr QLatin1StringView ProfileInterface{
    "org.freedesktop.NetworkManager.Settings.Connection"};
inline constexpr QLatin1StringView Ip4Interface{"org.freedesktop.NetworkManager.IP4Config"};
inline constexpr QLatin1StringView Ip6Interface{"org.freedesktop.NetworkManager.IP6Config"};

// Dialogue avec NetworkManager sur le bus système. Les lectures sont bloquantes (et immédiates si
// le service est absent) ; les actions sont asynchrones, à suivre avec un QDBusPendingCallWatcher.
class NetworkManager : public QObject {
  Q_OBJECT

 public:
  explicit NetworkManager(const QDBusConnection& bus = QDBusConnection::systemBus(),
                          QObject* parent = nullptr);

  // ---- Lecture ----
  [[nodiscard]] std::expected<Objects, QDBusError> objects() const;
  // Profil sans ses secrets, prêt à être renvoyé à update().
  [[nodiscard]] std::expected<Settings, QDBusError> settings(const QDBusObjectPath& profile) const;
  // Droit de l'utilisateur (« yes », « no », « auth »), vide si inconnu.
  [[nodiscard]] QString permission(const QString& name) const;

  // ---- Actions ----
  std::expected<void, QDBusError> setWirelessEnabled(bool enabled);
  QDBusPendingCall setNetworkingEnabled(bool enabled);
  // « / » pour un profil, un appareil ou un point d'accès laissé au choix de NetworkManager.
  QDBusPendingCall activate(const QDBusObjectPath& profile, const QDBusObjectPath& device,
                            const QDBusObjectPath& specific = QDBusObjectPath{QStringLiteral("/")});
  QDBusPendingCall addAndActivate(const Settings& settings, const QDBusObjectPath& device,
                                  const QDBusObjectPath& specific);
  QDBusPendingCall add(const Settings& settings);
  // Remplace le profil. Ses secrets enregistrés sont relus et conservés, sauf ceux présents dans
  // « settings » ; en cas d'impossibilité, rien n'est écrit.
  std::expected<QDBusPendingCall, QDBusError> update(const QDBusObjectPath& profile,
                                                     Settings settings);
  QDBusPendingCall remove(const QDBusObjectPath& profile);
  QDBusPendingCall deactivate(const QDBusObjectPath& activeConnection);
  QDBusPendingCall disconnectDevice(const QDBusObjectPath& device);
  QDBusPendingCall requestScan(const QDBusObjectPath& device);

 signals:
  void changed();  // un objet ou une propriété a changé, ou le service est apparu / disparu
  void profileChanged(const QDBusObjectPath& profile);  // contenu modifié ou profil supprimé
  // Valeurs NMDeviceState et NMDeviceStateReason.
  void deviceStateChanged(const QDBusObjectPath& device, uint state, uint reason);
  // Valeurs NMActiveConnectionState et NMActiveConnectionStateReason.
  void activeStateChanged(const QDBusObjectPath& activeConnection, uint state, uint reason);

 private slots:
  void onInterfacesAdded(const QDBusMessage& message);
  void onInterfacesRemoved(const QDBusMessage& message);
  void onPropertiesChanged(const QDBusMessage& message);
  void onDeviceStateChanged(const QDBusMessage& message);
  void onActiveStateChanged(const QDBusMessage& message);
  void onProfileUpdated(const QDBusMessage& message);

 private:
  [[nodiscard]] QDBusMessage request(const QString& path, const QString& interface,
                                     const QString& method,
                                     const QVariantList& arguments = {}) const;
  [[nodiscard]] std::expected<QDBusMessage, QDBusError> call(const QDBusMessage& message) const;
  QDBusPendingCall send(const QString& path, const QString& interface, const QString& method,
                        const QVariantList& arguments = {});

  QDBusConnection m_bus;
  QDBusServiceWatcher m_watcher;
};

}  // namespace opela::network
