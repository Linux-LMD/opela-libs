#include "opela/config/desktop_settings.hpp"

#include <QDir>
#include <QFile>
#include <QSettings>
#include <QStandardPaths>
#include <algorithm>

namespace opela::config {

namespace {
const QString kWallpaper = QStringLiteral("desktop/wallpaper");
const QString kClockSeconds = QStringLiteral("panel/clockSeconds");
const QString kKeyboardLayout = QStringLiteral("keyboard/layout");
const QString kRepeatRate = QStringLiteral("keyboard/repeatRate");
const QString kRepeatDelay = QStringLiteral("keyboard/repeatDelay");
const QString kDisplayMode = QStringLiteral("display/mode");
const QString kDisplayScale = QStringLiteral("display/scale");
const QString kThemeMode = QStringLiteral("appearance/theme");
const QString kAccent = QStringLiteral("appearance/accent");
const QString kTaskbarAlignment = QStringLiteral("panel/alignment");
const QString kFloatingPanel = QStringLiteral("panel/floating");
const QString kPanelEdge = QStringLiteral("panel/edge");
const QString kIconPositions = QStringLiteral("desktop/iconPositions");
const QString kCornerRadius = QStringLiteral("appearance/cornerRadius");
const QString kTextSize = QStringLiteral("appearance/textSize");
constexpr int kMaxCornerRadius = 20;
}  // namespace

DesktopSettings::DesktopSettings(QObject* parent) : QObject{parent} {
  const QString dir = QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) +
                      QStringLiteral("/opela");
  path_ = dir + QStringLiteral("/desktop.ini");
  if (!QDir{}.mkpath(dir) || !watcher_.addPath(dir)) {
    qWarning("opela : impossible de surveiller %s", qUtf8Printable(dir));
  }

  // QSettings remplace le fichier à l'écriture : on surveille aussi le dossier, et on
  // réarme la surveillance du fichier après chaque changement.
  connect(&watcher_, &QFileSystemWatcher::directoryChanged, this, &DesktopSettings::reload);
  connect(&watcher_, &QFileSystemWatcher::fileChanged, this, &DesktopSettings::reload);
  reload();
}

QString DesktopSettings::wallpaper() const { return value(kWallpaper, QString{}).toString(); }
void DesktopSettings::setWallpaper(const QString& id) { store(kWallpaper, id); }

bool DesktopSettings::clockSeconds() const { return value(kClockSeconds, false).toBool(); }
void DesktopSettings::setClockSeconds(const bool enabled) { store(kClockSeconds, enabled); }

QString DesktopSettings::keyboardLayout() const {
  return value(kKeyboardLayout, QString{}).toString();
}
void DesktopSettings::setKeyboardLayout(const QString& layout) { store(kKeyboardLayout, layout); }

int DesktopSettings::repeatRate() const { return value(kRepeatRate, 25).toInt(); }
void DesktopSettings::setRepeatRate(const int per_second) { store(kRepeatRate, per_second); }

int DesktopSettings::repeatDelay() const { return value(kRepeatDelay, 600).toInt(); }
void DesktopSettings::setRepeatDelay(const int milliseconds) { store(kRepeatDelay, milliseconds); }

QString DesktopSettings::displayMode() const { return value(kDisplayMode, QString{}).toString(); }
void DesktopSettings::setDisplayMode(const QString& mode) { store(kDisplayMode, mode); }

double DesktopSettings::displayScale() const { return value(kDisplayScale, 1.0).toDouble(); }
void DesktopSettings::setDisplayScale(const double scale) { store(kDisplayScale, scale); }

QString DesktopSettings::themeMode() const {
  return value(kThemeMode, QStringLiteral("light")).toString();
}
void DesktopSettings::setThemeMode(const QString& mode) { store(kThemeMode, mode); }

QString DesktopSettings::accent() const {
  return value(kAccent, QStringLiteral("blue")).toString();
}
void DesktopSettings::setAccent(const QString& id) { store(kAccent, id); }

QString DesktopSettings::taskbarAlignment() const {
  return value(kTaskbarAlignment, QStringLiteral("center")).toString();
}
void DesktopSettings::setTaskbarAlignment(const QString& alignment) {
  store(kTaskbarAlignment, alignment);
}

bool DesktopSettings::floatingPanel() const { return value(kFloatingPanel, true).toBool(); }
void DesktopSettings::setFloatingPanel(bool floating) { store(kFloatingPanel, floating); }

// Le fichier peut être édité à la main : la valeur est bornée à la lecture comme à l'écriture.
int DesktopSettings::cornerRadius() const {
  return std::clamp(value(kCornerRadius, 12).toInt(), 0, kMaxCornerRadius);
}
void DesktopSettings::setCornerRadius(int pixels) {
  store(kCornerRadius, std::clamp(pixels, 0, kMaxCornerRadius));
}

QString DesktopSettings::textSize() const {
  return value(kTextSize, QStringLiteral("normal")).toString();
}
void DesktopSettings::setTextSize(const QString& size) { store(kTextSize, size); }

QVariant DesktopSettings::value(const QString& key, const QVariant& fallback) const {
  return values_.value(key, fallback);
}

QVariantMap DesktopSettings::read_file() const {
  const QSettings file{path_, QSettings::IniFormat};
  QVariantMap values;
  for (const QString& key : file.allKeys()) values.insert(key, file.value(key));
  return values;
}

void DesktopSettings::reload() {
  watch_file();
  QVariantMap values = read_file();
  if (values == values_) return;
  values_ = std::move(values);
  emit changed();
}

void DesktopSettings::watch_file() {
  if (QFile::exists(path_) && !watcher_.files().contains(path_)) watcher_.addPath(path_);
}

void DesktopSettings::store(const QString& key, const QVariant& value) {
  {
    QSettings file{path_, QSettings::IniFormat};
    file.setValue(key, value);
    file.sync();
    if (file.status() != QSettings::NoError) {
      qWarning("opela : échec d'écriture de %s", qUtf8Printable(path_));
    }
  }
  reload();
}

DesktopSettings::PanelEdge DesktopSettings::panelEdge() const {
  const QString edge = value(kPanelEdge, QStringLiteral("bottom")).toString();
  if (edge == QStringLiteral("top")) {
    return TOP;
  }
  if (edge == QStringLiteral("left")) {
    return LEFT;
  }
  if (edge == QStringLiteral("right")) {
    return RIGHT;
  }
  return BOTTOM;
}
void DesktopSettings::setPanelEdge(const PanelEdge edge) {
  switch (edge) {
    case TOP:
      store(kPanelEdge, QStringLiteral("top"));
      break;
    case LEFT:
      store(kPanelEdge, QStringLiteral("left"));
      break;
    case RIGHT:
      store(kPanelEdge, QStringLiteral("right"));
      break;
    case BOTTOM:
      store(kPanelEdge, QStringLiteral("bottom"));
      break;
  }
}

// Un fichier INI relit une liste d'un seul élément comme une chaîne : toStringList() couvre les deux.
QStringList DesktopSettings::iconPositions() const {
  return value(kIconPositions, QStringList{}).toStringList();
}
void DesktopSettings::setIconPositions(const QStringList& positions) {
  store(kIconPositions, positions);
}

}  // namespace opela::config
