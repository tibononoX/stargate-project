use core::marker::PhantomData;

/// A row of a table, which knows when its thing is gone.
pub struct Id<T> {
    row: u32,
    age: u32,
    of: PhantomData<fn() -> T>,
}
impl<T> Clone for Id<T> {
    fn clone(&self) -> Id<T> {
        *self
    }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, o: &Id<T>) -> bool {
        (self.row, self.age) == (o.row, o.age)
    }
}
impl<T> Eq for Id<T> {}
impl<T> core::hash::Hash for Id<T> {
    fn hash<H: core::hash::Hasher>(&self, h: &mut H) {
        (self.row, self.age).hash(h);
    }
}
impl<T> core::fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}", self.row, self.age)
    }
}
impl<T> Id<T> {
    pub fn row(self) -> usize {
        self.row as usize
    }
}

struct Row<T> {
    age: u32,
    thing: Option<T>,
}

/// Things by id, in a room told at the start: none is asked for later.
pub struct Table<T> {
    rows: Vec<Row<T>>,
    free: Vec<u32>,
}

impl<T> Table<T> {
    pub fn new(room: usize) -> Table<T> {
        Table { rows: (0..room).map(|_| Row { age: 0, thing: None }).collect(), free: (0..room as u32).rev().collect() }
    }
    /// None when it is full.
    pub fn add(&mut self, thing: T) -> Option<Id<T>> {
        let row = self.free.pop()?;
        let r = &mut self.rows[row as usize];
        r.thing = Some(thing);
        Some(Id { row, age: r.age, of: PhantomData })
    }
    pub fn take(&mut self, id: Id<T>) -> Option<T> {
        let r = self.rows.get_mut(id.row()).filter(|r| r.age == id.age)?;
        let thing = r.thing.take()?;
        r.age = r.age.wrapping_add(1);
        self.free.push(id.row);
        Some(thing)
    }
    pub fn get(&self, id: Id<T>) -> Option<&T> {
        self.rows.get(id.row()).filter(|r| r.age == id.age)?.thing.as_ref()
    }
    pub fn get_mut(&mut self, id: Id<T>) -> Option<&mut T> {
        self.rows.get_mut(id.row()).filter(|r| r.age == id.age)?.thing.as_mut()
    }
    pub fn each(&self) -> impl Iterator<Item = (Id<T>, &T)> {
        self.rows.iter().enumerate().filter_map(|(k, r)| Some((Id { row: k as u32, age: r.age, of: PhantomData }, r.thing.as_ref()?)))
    }
    pub fn len(&self) -> usize {
        self.rows.len() - self.free.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_knows_when_its_thing_is_gone() {
        let mut t = Table::new(2);
        let a = t.add("a").expect("room");
        let b = t.add("b").expect("room");
        assert!(t.add("c").is_none());
        assert_eq!(t.take(a), Some("a"));
        let c = t.add("c").expect("room");
        assert_eq!((a.row(), t.get(a), t.get(c), t.get(b)), (c.row(), None, Some(&"c"), Some(&"b")));
        assert_eq!((t.take(a), t.len(), t.each().count()), (None, 2, 2));
    }
}
