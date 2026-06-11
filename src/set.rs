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
    
    fn union(&self, other: &Self) -> Self;
    fn intersection(&self, other: &Self) -> Self;
    fn difference(&self, other: &Self) -> Self;
    fn symmetric_difference(&self, other: &Self) -> Self;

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