#pragma once

#include <QFileSystemWatcher>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QtQml/qqmlregistration.h>

namespace opela::config {

// Écran principal tel que le publie le compositeur dans <runtime>/opela/outputs.ini.
class DisplayInfo : public QObject {
  Q_OBJECT
  QML_ELEMENT
  QML_SINGLETON
  Q_PROPERTY(QString name READ name NOTIFY changed)
  Q_PROPERTY(int width READ width NOTIFY changed)
  Q_PROPERTY(int height READ height NOTIFY changed)
  Q_PROPERTY(QStringList modes READ modes NOTIFY changed)  // « 1920x1080@60000 »

 public:
  explicit DisplayInfo(QObject* parent = nullptr);

  [[nodiscard]] QString name() const { return name_; }
  [[nodiscard]] int width() const noexcept { return width_; }
  [[nodiscard]] int height() const noexcept { return height_; }
  [[nodiscard]] QStringList modes() const { return modes_; }

 signals:
  void changed();

 private:
  void reload();

  QString path_;
  QFileSystemWatcher watcher_;
  QString name_;
  int width_{0};
  int height_{0};
  QStringList modes_;
};

}  // namespace opela::config
