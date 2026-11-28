#pragma once

#include <QString>

namespace opela::ui {

struct AppInfo {
  QString id;            // app_id Wayland et nom du fichier .desktop, ex. « opela-files »
  QString display_name;  // nom affiché à l'utilisateur
  QString qml_module;    // URI du module QML qui fournit le type « Main »
};

// Crée l'application Qt, charge « Main » depuis le module QML et exécute la boucle d'événements.
// Retourne le code de sortie du processus.
[[nodiscard]] int run_application(int argc, char* argv[], const AppInfo& info);

}  // namespace opela::ui
