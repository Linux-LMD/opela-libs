# opela_ui  : module QML Opela.Ui (composants partagés).
# Opela::App : démarrage C++ commun des applications ; embarque les modules QML Opela.
if(NOT TARGET Qt6::Quick)
  return()
endif()

set_source_files_properties(qml/IconPaths.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

qt_add_library(opela_ui STATIC)
qt_add_qml_module(opela_ui
  URI Opela.Ui
  VERSION 1.0
  QML_FILES
    qml/AppWindow.qml
    qml/ChoiceGroup.qml
    qml/EmptyState.qml
    qml/IconPaths.qml
    qml/Sidebar.qml
    qml/SidebarLayout.qml
    qml/TextButton.qml)

target_link_libraries(opela_ui PRIVATE Qt6::Quick)
opela_apply_defaults(opela_ui)

qt_add_library(opela_app STATIC
  application.cpp
  application.hpp)
add_library(Opela::App ALIAS opela_app)

target_include_directories(opela_app PUBLIC "${PROJECT_SOURCE_DIR}/libs")
target_link_libraries(opela_app
  PUBLIC Qt6::Core
  PRIVATE Qt6::Gui Qt6::Qml Qt6::Quick opela_uiplugin opela_styleplugin
          opela_configplugin)
target_compile_definitions(opela_app
  PRIVATE QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII QT_STRICT_ITERATORS
          OPELA_VERSION="${PROJECT_VERSION}")
opela_apply_defaults(opela_app)
