# Module QML Opela.Style : design tokens.
if(NOT TARGET Qt6::Quick)
  return()
endif()

set_source_files_properties(qml/Theme.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

qt_add_library(opela_style STATIC)
qt_add_qml_module(opela_style
  URI Opela.Style
  VERSION 1.0
  QML_FILES
    qml/Theme.qml)

target_link_libraries(opela_style PRIVATE Qt6::Quick)
opela_apply_defaults(opela_style)
