# opela_config : réglages du bureau partagés entre le shell et les applications (module QML Opela.Config).
if(NOT TARGET Qt6::Quick)
  return()
endif()

qt_add_library(opela_config STATIC
        bluetooth.cpp
        bluetooth.hpp)
qt_add_qml_module(opela_config
  URI Opela.Config
  VERSION 1.0
  SOURCES
    desktop_settings.hpp
    desktop_settings.cpp
    display_info.hpp
    display_info.cpp)

# Le code d'enregistrement QML généré inclut l'en-tête par son seul nom de fichier.
target_include_directories(opela_config
  PUBLIC "${PROJECT_SOURCE_DIR}/libs"
  PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}")
target_link_libraries(opela_config PUBLIC Qt6::Core Qt6::Qml)
target_compile_definitions(opela_config
  PRIVATE QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII QT_STRICT_ITERATORS)
opela_apply_defaults(opela_config)
