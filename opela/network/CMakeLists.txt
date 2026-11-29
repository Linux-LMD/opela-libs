# opela_network : client D-Bus de NetworkManager.
if(NOT TARGET Qt6::Quick)
  return()
endif()

qt_add_library(opela_network STATIC
  network_manager.cpp
  network_manager.hpp)

target_include_directories(opela_network PUBLIC "${PROJECT_SOURCE_DIR}/libs")
target_link_libraries(opela_network PUBLIC Qt6::Core Qt6::DBus)
target_compile_definitions(opela_network
  PRIVATE QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII QT_STRICT_ITERATORS)
set_target_properties(opela_network PROPERTIES AUTOMOC ON)
opela_apply_defaults(opela_network)
