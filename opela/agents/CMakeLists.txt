# opela_agents : réglages du bureau partagés entre le shell et les applications (module QML Opela.Agents).
if(NOT TARGET Qt6::Quick)
  return()
endif()

qt_add_library(opela_agents STATIC
        bluez_agent.cpp
        bluez_agent.hpp)
qt_add_qml_module(opela_agents
        URI Opela.Agents
        VERSION 1.0
        SOURCES
)

# Le code d'enregistrement QML généré inclut l'en-tête par son seul nom de fichier.
target_include_directories(opela_agents
        PUBLIC "${PROJECT_SOURCE_DIR}/libs"
        PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}")
target_link_libraries(opela_agents PUBLIC Qt6::Core Qt6::DBus Qt6::Qml)
target_compile_definitions(opela_agents
        PRIVATE QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII QT_STRICT_ITERATORS)
opela_apply_defaults(opela_agents)
