#include "opela/ui/application.hpp"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QtQml/qqmlextensionplugin.h>

// Modules QML liés statiquement : leurs plugins doivent être importés explicitement.
Q_IMPORT_QML_PLUGIN(Opela_ConfigPlugin)
Q_IMPORT_QML_PLUGIN(Opela_StylePlugin)
Q_IMPORT_QML_PLUGIN(Opela_UiPlugin)

namespace opela::ui {

int run_application(int argc, char* argv[], const AppInfo& info) {
  QGuiApplication app{argc, argv};
  QGuiApplication::setApplicationName(info.id);
  QGuiApplication::setApplicationDisplayName(info.display_name);
  QGuiApplication::setApplicationVersion(QStringLiteral(OPELA_VERSION));
  QGuiApplication::setDesktopFileName(info.id);

  QQmlApplicationEngine engine;
  engine.loadFromModule(info.qml_module, QStringLiteral("Main"));
  if (engine.rootObjects().isEmpty()) return 1;

  return QGuiApplication::exec();
}

}  // namespace opela::ui
