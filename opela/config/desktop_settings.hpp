#pragma once

#include <QFileSystemWatcher>
#include <QObject>
#include <QStringList>
#include <QString>
#include <QVariant>
#include <QtQml/qqmlregistration.h>

namespace opela::config {

// Réglages du bureau, enregistrés dans <config utilisateur>/opela/desktop.ini.
// Le fichier est surveillé : une modification faite par l'application Paramètres est
// répercutée en direct dans le shell. Le compositeur lit le même fichier (clavier, écran).
class DesktopSettings : public QObject {
  Q_OBJECT
  QML_ELEMENT
  QML_SINGLETON

 public:
  // Bord de l'écran où se place la barre des tâches (« bottom » dans le fichier, par défaut).
  enum PanelEdge { BOTTOM, LEFT, RIGHT, TOP };
  Q_ENUM(PanelEdge)

  Q_PROPERTY(QString wallpaper READ wallpaper WRITE setWallpaper NOTIFY changed)
  Q_PROPERTY(bool clockSeconds READ clockSeconds WRITE setClockSeconds NOTIFY changed)
  Q_PROPERTY(QString keyboardLayout READ keyboardLayout WRITE setKeyboardLayout NOTIFY changed)
  Q_PROPERTY(int repeatRate READ repeatRate WRITE setRepeatRate NOTIFY changed)
  Q_PROPERTY(int repeatDelay READ repeatDelay WRITE setRepeatDelay NOTIFY changed)
  Q_PROPERTY(QString displayMode READ displayMode WRITE setDisplayMode NOTIFY changed)
  Q_PROPERTY(double displayScale READ displayScale WRITE setDisplayScale NOTIFY changed)
  Q_PROPERTY(QString themeMode READ themeMode WRITE setThemeMode NOTIFY changed)
  Q_PROPERTY(QString accent READ accent WRITE setAccent NOTIFY changed)
  Q_PROPERTY(QString taskbarAlignment READ taskbarAlignment WRITE setTaskbarAlignment NOTIFY changed)
  Q_PROPERTY(bool floatingPanel READ floatingPanel WRITE setFloatingPanel NOTIFY changed)
  Q_PROPERTY(PanelEdge panelEdge READ panelEdge WRITE setPanelEdge NOTIFY changed)
  Q_PROPERTY(QStringList iconPositions READ iconPositions WRITE setIconPositions NOTIFY changed)
  Q_PROPERTY(int cornerRadius READ cornerRadius WRITE setCornerRadius NOTIFY changed)
  Q_PROPERTY(QString textSize READ textSize WRITE setTextSize NOTIFY changed)

 public:
  explicit DesktopSettings(QObject* parent = nullptr);

  // Identifiant du fond d'écran (cf. Theme.wallpapers) ; vide = fond par défaut.
  [[nodiscard]] QString wallpaper() const;
  void setWallpaper(const QString& id);
  [[nodiscard]] bool clockSeconds() const;
  void setClockSeconds(bool enabled);
  // Disposition XKB (« fr », « us »...) ; vide = celle du système.
  [[nodiscard]] QString keyboardLayout() const;
  void setKeyboardLayout(const QString& layout);
  [[nodiscard]] int repeatRate() const;
  void setRepeatRate(int per_second);
  [[nodiscard]] int repeatDelay() const;
  void setRepeatDelay(int milliseconds);
  // « 1920x1080@60000 » (mHz) ; vide = mode préféré de l'écran.
  [[nodiscard]] QString displayMode() const;
  void setDisplayMode(const QString& mode);
  [[nodiscard]] double displayScale() const;
  void setDisplayScale(double scale);
  // Apparence. Le shell applique le thème, l'accent et la barre des tâches ; pas encore les coins ni
  // la taille du texte.
  // « light » (défaut), « dark » ou « auto ».
  [[nodiscard]] QString themeMode() const;
  void setThemeMode(const QString& mode);
  // Identifiant de couleur (cf. Theme.accents) ; « blue » par défaut.
  [[nodiscard]] QString accent() const;
  void setAccent(const QString& id);
  // « center » (défaut) ou « left ».
  [[nodiscard]] QString taskbarAlignment() const;
  void setTaskbarAlignment(const QString& alignment);
  [[nodiscard]] bool floatingPanel() const;
  void setFloatingPanel(bool floating);
  // En pixels, borné à [0, 20].
  [[nodiscard]] int cornerRadius() const;
  void setCornerRadius(int pixels);
  // « small », « normal » (défaut), « large » ou « xlarge ».
  [[nodiscard]] QString textSize() const;
  void setTextSize(const QString& size);

  // Bord de la barre ; en cas de valeur inconnue dans le fichier, le bas.
  [[nodiscard]] PanelEdge panelEdge() const;
  void setPanelEdge(PanelEdge edge);

  // Cases des icônes du bureau, une entrée « clé colonne ligne » par icône (cases comptées depuis le
  // coin haut gauche de la grille). Une clé inconnue est ignorée ; une icône absente est placée par
  // le shell à la première case libre.
  [[nodiscard]] QStringList iconPositions() const;
  void setIconPositions(const QStringList& positions);

 signals:
  void changed();  // au moins un réglage a changé

 private:
  [[nodiscard]] QVariantMap read_file() const;
  [[nodiscard]] QVariant value(const QString& key, const QVariant& fallback) const;
  void store(const QString& key, const QVariant& value);
  void reload();
  void watch_file();

  QString path_;
  QFileSystemWatcher watcher_;
  QVariantMap values_;
};

}  // namespace opela::config
