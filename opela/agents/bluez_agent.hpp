//
// Created by Yohann on 30/11/2026.
//

#ifndef OPELA_BLUEZ_AGENT_HPP
#define OPELA_BLUEZ_AGENT_HPP
#include <QList>
#include <QMap>
#include <QObject>
#include <QString>
#include <QVariantMap>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusContext>
#include <QtDBus/QDBusError>
#include <QtDBus/QDBusMessage>
#include <QtDBus/QDBusObjectPath>
#include <QtDBus/QDBusServiceWatcher>
#include <expected>
#include <optional>

// Propriétés d'un objet BlueZ, par interface : a{sa{sv}}.
using BluezInterface = QMap<QString, QVariantMap>;
// Réponse de ObjectManager.GetManagedObjects : a{oa{sa{sv}}}.
using BluezObjects = QMap<QDBusObjectPath, BluezInterface>;

// Contrôleur Bluetooth de la machine (org.bluez.Adapter1).
struct BluetoothAdapter {
  QDBusObjectPath path;
  QString address;
  QString name;
  bool powered = false;
  bool discoverable = false;  // visible des autres appareils
  bool pairable = false;      // accepte les appairages entrants
  bool discovering = false;   // recherche en cours
};

// Appareil connu ou détecté (org.bluez.Device1).
struct BluetoothDevice {
  QDBusObjectPath path;
  QDBusObjectPath adapter;
  QString address;
  QString name;
  QString icon;  // nom d'icône freedesktop, ex. « audio-headset »
  bool paired = false;
  bool trusted = false;
  bool blocked = false;
  bool connected = false;
  std::optional<qint16> rssi;  // force du signal, présente pendant la recherche
  std::optional<quint8> battery;  // en %, si l'appareil la publie (org.bluez.Battery1)
  bool named = false;             // false : « name » n'est que l'adresse
};

// Dialogue avec BlueZ sur le bus système :
//  - informations : adapters(), devices(), signaux *Changed / *Removed ;
//  - appairer cette machine à un appareil : startDiscovery(), pair(), connectDevice() ;
//  - laisser un appareil s'appairer à elle : setDiscoverable(), puis répondre aux signaux
//  *Requested.
//
// BlueZ n'interroge l'agent qu'après registerAgent() : connecter les signaux avant. Une seule
// demande est en attente à la fois ; y répondre avec confirm(), providePinCode(), providePasskey()
// ou reject().
class BluezAgent : public QObject, protected QDBusContext {
  Q_OBJECT
  Q_CLASSINFO("D-Bus Interface", "org.bluez.Agent1")

 public:
  // Moyens de saisie et d'affichage de la machine : ils déterminent la méthode d'appairage.
  enum class Capability {
    DisplayOnly,
    DisplayYesNo,
    KeyboardOnly,
    NoInputNoOutput,
    KeyboardDisplay,
  };

  explicit BluezAgent(const QString& path = QStringLiteral("/org/opela/agent"),
                      const QDBusConnection& bus = QDBusConnection::systemBus(),
                      QObject* parent = nullptr);

  // Refuse la demande en attente et retire l'agent de BlueZ.
  ~BluezAgent() override;

  [[nodiscard]] bool isExported() const noexcept { return m_exported; }
  [[nodiscard]] bool isRegistered() const noexcept { return m_registered; }

  // Déclare l'agent à BlueZ et en fait l'agent par défaut (celui des appairages entrants).
  std::expected<void, QDBusError> registerAgent(
      Capability capability = Capability::KeyboardDisplay);

  // ---- Informations ----
  [[nodiscard]] std::expected<BluezObjects, QDBusError> managedObjects() const;
  [[nodiscard]] std::expected<QList<BluetoothAdapter>, QDBusError> adapters() const;
  [[nodiscard]] std::expected<QList<BluetoothDevice>, QDBusError> devices() const;

  // ---- Adaptateur ----
  std::expected<void, QDBusError> setPowered(const QDBusObjectPath& adapter, bool powered);
  std::expected<void, QDBusError> setPairable(const QDBusObjectPath& adapter, bool pairable);
  // timeoutSeconds : durée de visibilité, 0 = sans limite.
  std::expected<void, QDBusError> setDiscoverable(const QDBusObjectPath& adapter, bool discoverable,
                                                  quint32 timeoutSeconds = 180);
  std::expected<void, QDBusError> startDiscovery(const QDBusObjectPath& adapter) const;
  std::expected<void, QDBusError> stopDiscovery(const QDBusObjectPath& adapter) const;

  // ---- Appareil ----
  // Asynchrones (BlueZ interroge l'agent pendant l'appairage) : résultat par operationFinished().
  void pair(const QDBusObjectPath& device);
  void connectDevice(const QDBusObjectPath& device);
  void disconnectDevice(const QDBusObjectPath& device);
  std::expected<void, QDBusError> cancelPairing(const QDBusObjectPath& device) const;
  // Un appareil de confiance se reconnecte sans redemander d'autorisation.
  std::expected<void, QDBusError> setTrusted(const QDBusObjectPath& device, bool trusted);
  // Oublie l'appareil et son appairage.
  std::expected<void, QDBusError> removeDevice(const QDBusObjectPath& adapter,
                                               const QDBusObjectPath& device);

  // ---- Réponse à la demande en attente ; false si elle n'attend pas ce type de réponse ----
  bool confirm();  // confirmation, autorisation ou autorisation de service
  bool providePinCode(const QString& pinCode);  // 1 à 16 caractères
  bool providePasskey(quint32 passkey);         // 0 à 999999
  bool reject();                                // n'importe quelle demande

 public slots:
  // Méthodes de org.bluez.Agent1, appelées par BlueZ : seules exportées sur D-Bus (Q_SCRIPTABLE).
  Q_SCRIPTABLE void Release();
  Q_SCRIPTABLE QString RequestPinCode(const QDBusObjectPath& device);
  Q_SCRIPTABLE void DisplayPinCode(const QDBusObjectPath& device, const QString& pinCode);
  Q_SCRIPTABLE uint RequestPasskey(const QDBusObjectPath& device);
  Q_SCRIPTABLE void DisplayPasskey(const QDBusObjectPath& device, uint passkey, ushort entered);
  Q_SCRIPTABLE void RequestConfirmation(const QDBusObjectPath& device, uint passkey);
  Q_SCRIPTABLE void RequestAuthorization(const QDBusObjectPath& device);
  Q_SCRIPTABLE void AuthorizeService(const QDBusObjectPath& device, const QString& uuid);
  Q_SCRIPTABLE void Cancel();

 signals:
  // Demandes qui attendent une réponse.
  void pinCodeRequested(const QDBusObjectPath& device);
  void passkeyRequested(const QDBusObjectPath& device);
  // Le code (à six chiffres, zéros de tête compris) doit être le même sur les deux appareils.
  void confirmationRequested(const QDBusObjectPath& device, quint32 passkey);
  void authorizationRequested(const QDBusObjectPath& device);
  void serviceAuthorizationRequested(const QDBusObjectPath& device, const QString& uuid);
  // Codes à montrer à l'utilisateur, pour qu'il les tape sur l'autre appareil.
  void pinCodeDisplayed(const QDBusObjectPath& device, const QString& pinCode);
  void passkeyDisplayed(const QDBusObjectPath& device, quint32 passkey, quint16 entered);
  // Fermer la boîte de dialogue : la demande n'est plus valable.
  void requestCanceled();
  // BlueZ a libéré l'agent ou s'est arrêté : rappeler registerAgent() si besoin.
  void released();

  // method : « Pair », « Connect » ou « Disconnect » ; error.isValid() est faux en cas de succès.
  void operationFinished(const QDBusObjectPath& device, const QString& method,
                         const QDBusError& error);
  // Ajout ou changement de propriétés.
  void adapterChanged(const QDBusObjectPath& adapter);
  void deviceChanged(const QDBusObjectPath& device);
  void adapterRemoved(const QDBusObjectPath& adapter);
  void deviceRemoved(const QDBusObjectPath& device);

 private slots:
  void onInterfacesAdded(const QDBusObjectPath& object, const BluezInterface& interfaces);
  void onInterfacesRemoved(const QDBusObjectPath& object, const QStringList& interfaces);
  void onPropertiesChanged(const QString& interface, const QVariantMap& changed,
                           const QStringList& invalidated, const QDBusMessage& message);

 private:
  [[nodiscard]] bool calledByBluez();
  [[nodiscard]] bool awaits(QLatin1StringView method) const;
  void hold();
  void answer(const QDBusMessage& reply);
  void forget();
  [[nodiscard]] std::expected<QDBusMessage, QDBusError> call(
      const QString& path, const QString& interface, const QString& method,
      const QVariantList& arguments = {}) const;
  std::expected<void, QDBusError> callManager(const QString& method, const QVariantList& arguments);
  std::expected<void, QDBusError> writeProperty(const QDBusObjectPath& object,
                                                const QString& interface, const QString& name,
                                                const QVariant& value);
  void callDeviceAsync(const QDBusObjectPath& device, const QString& method);

  QDBusConnection m_bus;
  QDBusObjectPath m_path;
  QDBusServiceWatcher m_watcher;
  bool m_exported = false;
  bool m_registered = false;
  std::optional<QDBusMessage> m_pending;
};

#endif  // OPELA_BLUEZ_AGENT_HPP
