#include "opela/config/display_info.hpp"

#include <QDir>
#include <QSettings>
#include <QStandardPaths>

namespace opela::config {

DisplayInfo::DisplayInfo(QObject* parent) : QObject{parent} {
  const QString dir = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation) +
                      QStringLiteral("/opela");
  path_ = dir + QStringLiteral("/outputs.ini");
  // Le compositeur remplace le fichier : surveiller le dossier suffit.
  if (QDir{}.mkpath(dir)) watcher_.addPath(dir);
  connect(&watcher_, &QFileSystemWatcher::directoryChanged, this, &DisplayInfo::reload);
  reload();
}

void DisplayInfo::reload() {
  QSettings file{path_, QSettings::IniFormat};
  file.sync();
  name_ = file.value(QStringLiteral("output/name")).toString();
  width_ = file.value(QStringLiteral("output/width")).toInt();
  height_ = file.value(QStringLiteral("output/height")).toInt();
  modes_ = file.value(QStringLiteral("output/modes")).toStringList();
  modes_.removeAll(QString{});
  modes_.removeDuplicates();
  emit changed();
}

}  // namespace opela::config
