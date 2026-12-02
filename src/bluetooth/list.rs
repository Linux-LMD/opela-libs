//! Liste clé → valeur à mises à jour incrémentales (port de `KeyedListModel` et de
//! `BluetoothDeviceModel`) : [`KeyedList::update`] ne renvoie que les différences, pour que
//! l'interface conserve ses lignes (et le focus clavier) pendant les actualisations fréquentes.

/// Élément identifié par une clé unique dans sa liste.
pub trait Keyed {
    fn key(&self) -> &str;
}

/// Différence élémentaire, à appliquer dans l'ordre reçu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change<T> {
    /// La ligne `row` disparaît.
    Removed { row: usize },
    /// Nouvel élément inséré à la ligne `row`.
    Inserted { row: usize, item: T },
    /// L'élément de la ligne `from` passe à la ligne `to` (après retrait de `from`).
    Moved { from: usize, to: usize },
    /// Le contenu de la ligne `row` change.
    Changed { row: usize, item: T },
}

/// Liste ordonnée d'éléments à clés uniques.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyedList<T> {
    items: Vec<T>,
}

impl<T> Default for KeyedList<T> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<T: Keyed + Clone + PartialEq> KeyedList<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[T] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Remplace le contenu par `wanted` (les clés doivent être uniques) et renvoie les
    /// différences : retraits, puis, ligne par ligne, insertion, déplacement et mise à jour.
    pub fn update(&mut self, wanted: &[T]) -> Vec<Change<T>> {
        let mut changes = Vec::new();

        for row in (0..self.items.len()).rev() {
            let key = self.items[row].key();
            if !wanted.iter().any(|w| w.key() == key) {
                self.items.remove(row);
                changes.push(Change::Removed { row });
            }
        }

        for (row, want) in wanted.iter().enumerate() {
            let found = (row..self.items.len()).find(|&i| self.items[i].key() == want.key());
            match found {
                None => {
                    self.items.insert(row, want.clone());
                    changes.push(Change::Inserted {
                        row,
                        item: want.clone(),
                    });
                }
                Some(found) => {
                    if found != row {
                        let item = self.items.remove(found);
                        self.items.insert(row, item);
                        changes.push(Change::Moved { from: found, to: row });
                    }
                    if self.items[row] != *want {
                        self.items[row] = want.clone();
                        changes.push(Change::Changed {
                            row,
                            item: want.clone(),
                        });
                    }
                }
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    struct Item(&'static str, u8);
    impl Keyed for Item {
        fn key(&self) -> &str {
            self.0
        }
    }

    /// Rejoue les changements sur un `Vec`, comme le ferait une interface.
    fn replay(mut view: Vec<Item>, changes: &[Change<Item>]) -> Vec<Item> {
        for change in changes {
            match change {
                Change::Removed { row } => {
                    view.remove(*row);
                }
                Change::Inserted { row, item } => view.insert(*row, item.clone()),
                Change::Moved { from, to } => {
                    let item = view.remove(*from);
                    view.insert(*to, item);
                }
                Change::Changed { row, item } => view[*row] = item.clone(),
            }
        }
        view
    }

    #[test]
    fn stable_update_emits_nothing() {
        let mut list = KeyedList::new();
        let a = [Item("a", 1), Item("b", 2)];
        list.update(&a);
        assert!(list.update(&a).is_empty());
    }

    #[test]
    fn mixed_update_replays_to_the_target() {
        let mut list = KeyedList::new();
        let first = vec![Item("a", 1), Item("b", 2), Item("c", 3), Item("d", 4)];
        list.update(&first);
        let target = vec![Item("c", 3), Item("e", 5), Item("a", 9), Item("d", 4)];
        let changes = list.update(&target);
        assert_eq!(list.items(), target.as_slice());
        assert_eq!(replay(first, &changes), target);
        assert!(changes.contains(&Change::Removed { row: 1 }));
    }

    #[test]
    fn update_to_empty() {
        let mut list = KeyedList::new();
        list.update(&[Item("a", 1)]);
        assert_eq!(list.update(&[]), vec![Change::Removed { row: 0 }]);
        assert!(list.is_empty());
    }
}
