trait Set<T> {
    fn len(&self) -> usize;
    
    fn insert(&mut self, item: T) -> bool;
    fn remove(&mut self, item: &T) -> bool;
    fn contains(&self, item: &T) -> bool;
    
    fn union(&self, other: &Self) -> Self;
    fn intersection(&self, other: &Self) -> Self;
    fn difference(&self, other: &Self) -> Self;
    fn symmetric_difference(&self, other: &Self) -> Self;

    fn is_subset(&self, other: &Self) -> bool;
    fn is_superset(&self, other: &Self) -> bool;
    fn is_disjoint(&self, other: &Self) -> bool;
}