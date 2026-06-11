trait Set<T: Eq> {
    type Iter<'a>: Iterator<Item = &'a T>
    where
        Self: 'a,
        T: 'a;

    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn insert(&mut self, item: T) -> bool;
    fn remove(&mut self, item: &T) -> bool;
    fn contains(&self, item: &T) -> bool;

    fn is_subset(&self, other: &Self) -> bool {
        self.iter().all(|item| other.contains(item))
    }
    fn is_superset(&self, other: &Self) -> bool {
        other.is_subset(self)
    }
    fn is_disjoint(&self, other: &Self) -> bool {
        self.iter().all(|item| !other.contains(item))
    }

    fn iter(&self) -> Self::Iter<'_>;
}

struct VecSet<T: Eq> {
    items: Vec<T>,
}

impl<T: Eq> VecSet<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }
}

impl<T: Eq> Set<T> for VecSet<T> {
    type Iter<'a>
        = std::slice::Iter<'a, T>
    where
        Self: 'a,
        T: 'a;

    fn len(&self) -> usize {
        self.items.len()
    }

    fn insert(&mut self, item: T) -> bool {
        if !self.items.contains(&item) {
            self.items.push(item)
        }
        false
    }

    fn remove(&mut self, item: &T) -> bool {
        if let Some(pos) = self.items.iter().position(|x| x == item) {
            self.items.swap_remove(pos);
            true
        } else {
            false
        }
    }

    fn contains(&self, item: &T) -> bool {
        self.items.contains(item)
    }

    fn iter(&self) -> Self::Iter<'_> {
        self.items.iter()
    }
}
