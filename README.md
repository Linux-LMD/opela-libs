Bibliothèques partagées, dans `opela/` :
- `style` : thème et design tokens (module QML `Opela.Style`) ;
- `ui` : composants QML (module `Opela.Ui`) et démarrage commun des applications (`Opela::App`) ;
- `config` : réglages du bureau (module `Opela.Config`), enregistrés dans `~/.config/opela/desktop.ini` ;
- `agents` : agent d'appairage Bluetooth (BlueZ, D-Bus) ;
- `network` : client D-Bus de NetworkManager.

En-têtes et sources sont côte à côte ; les fichiers QML sont dans `qml/`. L'inclusion se fait depuis
`libs/` : `#include "opela/<lib>/<fichier>.hpp"`.

Pour ajouter une lib : créer `opela/<lib>/CMakeLists.txt` et la déclarer dans `CMakeLists.txt`.
