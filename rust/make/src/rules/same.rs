use std::collections::{HashMap, HashSet};

use naga::{Block, Expression as E, Function, GlobalVariable, Handle, LocalVariable, Module, Statement as S};

pub type Fun = Handle<Function>;
pub type Ex = Handle<naga::Expression>;

/// What a pointer comes to: whose place it is, and the indices on the way that are worked out as it runs.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Base {
    Local(Handle<LocalVariable>),
    Global(Handle<GlobalVariable>),
    Argument(u32),
}

pub fn base_of(f: &Function, mut e: Ex) -> Option<(Base, Vec<Ex>)> {
    let mut indices = Vec::new();
    loop {
        match f.expressions[e] {
            E::Access { base, index } => {
                indices.push(index);
                e = base;
            }
            E::AccessIndex { base, .. } => e = base,
            E::LocalVariable(v) => return Some((Base::Local(v), indices)),
            E::GlobalVariable(v) => return Some((Base::Global(v), indices)),
            E::FunctionArgument(k) => return Some((Base::Argument(k), indices)),
            _ => return None,
        }
    }
}

/// What differs from lane to lane; all else is the same for the eight, and worked out once.
#[derive(Default)]
pub struct Differs {
    pub locals: HashSet<(Fun, Handle<LocalVariable>)>,
    pub globals: HashSet<Handle<GlobalVariable>>,
    pub arguments: HashSet<(Fun, u32)>,
    pub results: HashSet<Fun>,
    /// Called where some lanes are off.
    pub masked: HashSet<Fun>,
    /// Some lanes return before others.
    pub returns: HashSet<Fun>,
    /// Some lanes leave it, or a turn of it, before others: loops by their order in their function.
    pub loops: HashSet<(Fun, u32)>,
    counters: HashMap<Fun, HashSet<Handle<LocalVariable>>>,
}

impl Differs {
    /// `entries`: the functions called from outside, with the arguments that are the same for the eight.
    pub fn of(module: &Module, entries: &[(Fun, Vec<u32>)]) -> Differs {
        let mut d = Differs::default();
        for (f, same) in entries {
            for k in 0..module.functions[*f].arguments.len() as u32 {
                if !same.contains(&k) {
                    d.arguments.insert((*f, k));
                }
            }
        }
        for (h, f) in module.functions.iter() {
            d.counters.insert(h, counters(f));
        }
        loop {
            let before = d.size();
            for (h, f) in module.functions.iter() {
                let mut walk = Walk { module, f, h, d: &mut d, loops: 0 };
                walk.block(&f.body, 0, &mut Vec::new());
            }
            if d.size() == before {
                return d;
            }
        }
    }

    fn size(&self) -> usize {
        self.locals.len() + self.globals.len() + self.arguments.len() + self.results.len() + self.masked.len() + self.returns.len() + self.loops.len()
    }

    pub fn base(&self, h: Fun, b: Base) -> bool {
        match b {
            Base::Local(v) => self.locals.contains(&(h, v)),
            Base::Global(v) => self.globals.contains(&v),
            Base::Argument(k) => self.arguments.contains(&(h, k)),
        }
    }

    pub fn value(&self, h: Fun, f: &Function, e: Ex) -> bool {
        let any = |l: &[Ex]| l.iter().any(|e| self.value(h, f, *e));
        match &f.expressions[e] {
            E::FunctionArgument(k) => self.arguments.contains(&(h, *k)),
            E::CallResult(g) => self.results.contains(g),
            E::Load { pointer } => base_of(f, *pointer).is_none_or(|(b, i)| self.base(h, b) || any(&i)),
            E::Compose { components, .. } => any(components),
            E::Access { base, index } => any(&[*base, *index]),
            E::AccessIndex { base, .. } => any(&[*base]),
            E::Splat { value, .. } => any(&[*value]),
            E::Swizzle { vector, .. } => any(&[*vector]),
            E::Unary { expr, .. } | E::As { expr, .. } | E::Bitcast { expr, .. } => any(&[*expr]),
            E::Relational { argument, .. } => any(&[*argument]),
            E::Binary { left, right, .. } => any(&[*left, *right]),
            E::Select { condition, accept, reject } => any(&[*condition, *accept, *reject]),
            E::Math { arg, arg1, arg2, arg3, .. } => any(&[*arg]) || [arg1, arg2, arg3].into_iter().flatten().any(|e| any(&[*e])),
            _ => false,
        }
    }
}

struct Walk<'a> {
    module: &'a Module,
    f: &'a Function,
    h: Fun,
    d: &'a mut Differs,
    loops: u32,
}

impl Walk<'_> {
    fn differs(&self, e: Ex) -> bool {
        self.d.value(self.h, self.f, e)
    }
    fn mark(&mut self, b: Base) {
        match b {
            Base::Local(v) => drop(self.d.locals.insert((self.h, v))),
            Base::Global(v) => drop(self.d.globals.insert(v)),
            Base::Argument(k) => drop(self.d.arguments.insert((self.h, k))),
        }
    }

    /// `split`: how many times over the lanes have parted since the function began; `inside`: the loops round it, each with how often they had at its start.
    /// Answers whether some lanes may be gone after it.
    fn block(&mut self, b: &Block, mut split: u32, inside: &mut Vec<(u32, u32)>) -> bool {
        let mut gone = false;
        for s in b {
            if self.statement(s, split, inside) && !gone {
                gone = true;
                split += 1;
            }
        }
        gone
    }

    fn statement(&mut self, s: &S, split: u32, inside: &mut Vec<(u32, u32)>) -> bool {
        match s {
            S::Block(b) => self.block(b, split, inside),
            S::If { condition, accept, reject } => {
                let inner = split + u32::from(self.differs(*condition));
                let a = self.block(accept, inner, inside);
                self.block(reject, inner, inside) || a
            }
            S::Loop { body, continuing, break_if } => {
                let id = self.loops;
                self.loops += 1;
                let inner = split + u32::from(self.d.loops.contains(&(self.h, id)));
                inside.push((id, inner));
                self.block(body, inner, inside);
                self.block(continuing, inner, inside);
                inside.pop();
                if break_if.is_some_and(|e| self.differs(e)) {
                    self.d.loops.insert((self.h, id));
                }
                self.d.returns.contains(&self.h) && has_return(body)
            }
            S::Break | S::Continue => {
                let Some((id, from)) = inside.last() else { return false };
                let parted = split > *from;
                if parted {
                    self.d.loops.insert((self.h, *id));
                }
                parted
            }
            S::Return { value } => {
                if split > 0 {
                    self.d.returns.insert(self.h);
                    self.d.loops.extend(inside.iter().map(|(id, _)| (self.h, *id)));
                }
                if split > 0 || value.is_some_and(|v| self.differs(v)) {
                    self.d.results.insert(self.h);
                }
                split > 0
            }
            S::Store { pointer, value } => {
                self.stored(*pointer, *value, split > 0);
                false
            }
            S::Call { function, arguments, .. } => {
                self.called(*function, arguments, split > 0 || self.d.masked.contains(&self.h));
                false
            }
            _ => false,
        }
    }

    fn stored(&mut self, pointer: Ex, value: Ex, parted: bool) {
        let Some((base, indices)) = base_of(self.f, pointer) else { return };
        let off = match base {
            Base::Local(v) => parted && !self.d.counters[&self.h].contains(&v),
            _ => parted || self.d.masked.contains(&self.h),
        };
        if off || self.differs(value) || indices.iter().any(|i| self.differs(*i)) {
            self.mark(base);
        }
    }

    fn called(&mut self, g: Fun, arguments: &[Ex], masked: bool) {
        if masked {
            self.d.masked.insert(g);
        }
        for (k, a) in arguments.iter().enumerate() {
            let k = k as u32;
            let pointer = matches!(self.module.types[self.module.functions[g].arguments[k as usize].ty].inner, naga::TypeInner::Pointer { .. });
            if pointer {
                let Some((base, _)) = base_of(self.f, *a) else { continue };
                if self.d.base(self.h, base) {
                    self.d.arguments.insert((g, k));
                } else if self.d.arguments.contains(&(g, k)) {
                    self.mark(base);
                }
            } else if self.differs(*a) {
                self.d.arguments.insert((g, k));
            }
        }
    }
}

fn has_return(b: &Block) -> bool {
    b.iter().any(|s| match s {
        S::Return { .. } => true,
        S::Block(b) => has_return(b),
        S::If { accept, reject, .. } => has_return(accept) || has_return(reject),
        S::Loop { body, continuing, .. } => has_return(body) || has_return(continuing),
        _ => false,
    })
}

/// The loops' counters: set just before their loop and in its last lines alone, read in it alone. The lanes still in a loop have all gone round it as often.
fn counters(f: &Function) -> HashSet<Handle<LocalVariable>> {
    let mut c = Counters { f, of: HashMap::new(), bad: HashSet::new(), before: HashMap::new(), loops: 0 };
    c.last_lines(&f.body);
    c.loops = 0;
    c.block(&f.body, &mut Vec::new());
    let placed = |v: &Handle<LocalVariable>| match c.before.get(v) {
        Some(n) => *n == 1,
        None => f.local_variables[*v].init.is_some(),
    };
    c.of.keys().filter(|v| !c.bad.contains(v) && placed(v)).copied().collect()
}

struct Counters<'a> {
    f: &'a Function,
    of: HashMap<Handle<LocalVariable>, u32>,
    bad: HashSet<Handle<LocalVariable>>,
    before: HashMap<Handle<LocalVariable>, u32>,
    loops: u32,
}

impl Counters<'_> {
    fn local(&self, pointer: Ex) -> Option<Handle<LocalVariable>> {
        match base_of(self.f, pointer) {
            Some((Base::Local(v), _)) => Some(v),
            _ => None,
        }
    }

    /// Which loop's last lines each is set in.
    fn last_lines(&mut self, b: &Block) {
        for s in b {
            match s {
                S::Block(b) => self.last_lines(b),
                S::If { accept, reject, .. } => {
                    self.last_lines(accept);
                    self.last_lines(reject);
                }
                S::Loop { body, continuing, .. } => {
                    let id = self.loops;
                    self.loops += 1;
                    self.last_lines(body);
                    self.last_lines(continuing);
                    for s in continuing {
                        if let S::Store { pointer, .. } = s
                            && let Some(v) = self.local(*pointer)
                            && self.of.insert(v, id).is_some_and(|o| o != id)
                        {
                            self.bad.insert(v);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn block(&mut self, b: &Block, inside: &mut Vec<(u32, bool)>) {
        let mut just = Vec::new();
        for s in b {
            match s {
                S::Store { pointer, .. } => self.set(*pointer, inside, &mut just),
                S::Emit(range) => {
                    for e in range.clone() {
                        if let E::Load { pointer } = self.f.expressions[e]
                            && let Some(v) = self.local(pointer)
                            && !inside.iter().any(|(id, _)| self.of.get(&v) == Some(id))
                        {
                            self.bad.insert(v);
                        }
                    }
                }
                S::Loop { body, continuing, .. } => {
                    let id = self.loops;
                    self.loops += 1;
                    for (v, of) in &self.of {
                        // (Set once where it is told, and its loop gone into again and again: the second time it is not begun anew.)
                        if *of == id && !just.contains(v) && (self.before.contains_key(v) || !inside.is_empty()) {
                            self.bad.insert(*v);
                        }
                    }
                    just.clear();
                    inside.push((id, false));
                    self.block(body, inside);
                    if let Some(l) = inside.last_mut() {
                        l.1 = true;
                    }
                    self.block(continuing, inside);
                    inside.pop();
                }
                S::Block(b) => self.block(b, inside),
                S::If { accept, reject, .. } => {
                    self.block(accept, inside);
                    self.block(reject, inside);
                }
                S::Call { arguments, .. } => {
                    let given: Vec<_> = arguments.iter().filter_map(|a| self.local(*a)).collect();
                    self.bad.extend(given);
                }
                _ => {}
            }
        }
    }

    fn set(&mut self, pointer: Ex, inside: &[(u32, bool)], just: &mut Vec<Handle<LocalVariable>>) {
        let Some(v) = self.local(pointer) else { return };
        if inside.last().is_some_and(|(id, last)| *last && self.of.get(&v) == Some(id)) {
            return;
        }
        *self.before.entry(v).or_default() += 1;
        just.push(v);
    }
}
