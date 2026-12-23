use std::fmt::Write;

use naga::{Block, Expression as E, Statement as S, TypeInner};

use super::Writer;
use super::same::{Base, Ex, Fun, base_of};

/// Where a statement stands. `on`: which of the text's names for the lanes in it, `on`, then `on1`...
#[derive(Clone, Copy)]
struct At {
    on: u32,
    /// All the lanes that came into the function, less those that returned, are in it.
    all: bool,
    /// Every lane of this turn of the loop round it is in it.
    turn: bool,
}

struct Flow<'w, 'a> {
    w: &'w mut Writer<'a>,
    h: Fun,
    loops: u32,
    names: u32,
    inside: Vec<(u32, bool)>,
    returns: bool,
    answers: bool,
}

pub fn body(w: &mut Writer<'_>, h: Fun, answers: bool) -> Result<(), String> {
    let returns = w.eight && w.d.returns.contains(&h);
    if returns && answers {
        let ty = w.p.module.functions[h].result.as_ref().ok_or("no answer")?.ty;
        let zero = w.zero(ty, true)?;
        writeln!(w.out, "let mut answer = {zero};").ok();
    }
    if returns {
        writeln!(w.out, "let mut back = M8::all(false);").ok();
    }
    let block = &w.p.module.functions[h].body;
    let mut f = Flow { w, h, loops: 0, names: 0, inside: Vec::new(), returns, answers };
    f.block(block, At { on: 0, all: true, turn: false })?;
    if returns && answers {
        f.line("answer");
    } else if answers && !matches!(block.last(), Some(S::Return { .. })) {
        f.line("unreachable!()");
    }
    Ok(())
}

fn on(k: u32) -> String {
    if k == 0 { "on".into() } else { format!("on{k}") }
}

impl Flow<'_, '_> {
    fn line(&mut self, s: &str) {
        self.w.out += s;
        self.w.out.push('\n');
    }

    /// Answers whether lanes that were on may be off after it.
    fn block(&mut self, b: &Block, at: At) -> Result<bool, String> {
        let mut open = 0;
        for s in b {
            if self.statement(s, at)? {
                self.line(&format!("if {}.any() {{", on(at.on)));
                open += 1;
            }
        }
        for _ in 0..open {
            self.line("}");
        }
        Ok(open > 0)
    }

    fn statement(&mut self, s: &S, at: At) -> Result<bool, String> {
        match s {
            S::Emit(range) => {
                for e in range.clone() {
                    self.emit(e)?;
                }
            }
            S::Block(b) => return self.block(b, at),
            S::If { condition, accept, reject } => return self.branch(*condition, accept, reject, at),
            S::Loop { body, continuing, break_if } => return self.turns(body, continuing, *break_if, at),
            S::Break | S::Continue => return self.leave(matches!(s, S::Break), at),
            S::Return { value } => return self.back(*value, at),
            S::Store { pointer, value } => self.store(*pointer, *value, at)?,
            S::Call { function, arguments, result } => self.call(*function, arguments, *result, at)?,
            other => return Err(format!("a rule cannot do {other:?}")),
        }
        Ok(false)
    }

    fn emit(&mut self, e: Ex) -> Result<(), String> {
        let f = &self.w.p.module.functions[self.h];
        let pointer = matches!(self.w.inner(self.h, e), TypeInner::Pointer { .. } | TypeInner::ValuePointer { .. });
        let told = matches!(f.expressions[e], E::Literal(_) | E::Constant(_) | E::ZeroValue(_) | E::FunctionArgument(_) | E::CallResult(_));
        if pointer || told {
            return Ok(());
        }
        let text = self.w.worked(self.h, e)?;
        writeln!(self.w.out, "let e{} = {text};", e.index()).ok();
        Ok(())
    }

    fn branch(&mut self, c: Ex, accept: &Block, reject: &Block, at: At) -> Result<bool, String> {
        let cond = self.w.value(self.h, c)?;
        if !self.w.differs(self.h, c) {
            self.line(&format!("if {cond} {{"));
            let a = self.block(accept, at)?;
            let mut b = false;
            if !reject.is_empty() {
                self.line("} else {");
                b = self.block(reject, at)?;
            }
            self.line("}");
            return Ok(a || b);
        }
        let mine = on(at.on);
        let (yes, no) = (self.names + 1, self.names + 2);
        self.names += 2;
        self.line(&format!("let mut {} = {mine} & {cond};\nlet mut {} = {mine} & !{cond};", on(yes), on(no)));
        let mut gone = false;
        for (name, b) in [(yes, accept), (no, reject)] {
            if !b.is_empty() {
                self.line(&format!("if {}.any() {{", on(name)));
                gone |= self.block(b, At { on: name, all: false, turn: false })?;
                self.line("}");
            }
        }
        if gone {
            self.line(&format!("{mine} = {} | {};", on(yes), on(no)));
        }
        Ok(gone)
    }

    fn turns(&mut self, body: &Block, continuing: &Block, break_if: Option<Ex>, at: At) -> Result<bool, String> {
        let id = self.loops;
        self.loops += 1;
        let apart = self.w.eight && self.w.d.loops.contains(&(self.h, id));
        self.inside.push((id, apart));
        let mut inner = At { turn: true, ..at };
        if apart {
            self.names += 1;
            inner = At { on: self.names, all: false, turn: true };
            self.line(&format!("let mut still{id} = {};", on(at.on)));
        }
        self.line(&format!("'l{id}: loop {{"));
        if apart {
            self.line(&format!("let mut {} = still{id};", on(inner.on)));
        }
        self.line(&format!("'b{id}: {{"));
        self.block(body, inner)?;
        self.line("}");
        if apart {
            self.line(&format!("if !still{id}.any() {{ break 'l{id}; }}\n{} = still{id};", on(inner.on)));
        }
        self.block(continuing, inner)?;
        if let Some(e) = break_if {
            let c = self.w.value(self.h, e)?;
            if self.w.differs(self.h, e) {
                self.line(&format!("still{id} = still{id} & !{c};\nif !still{id}.any() {{ break 'l{id}; }}"));
            } else {
                self.line(&format!("if {c} {{ break 'l{id}; }}"));
            }
        }
        self.line("}");
        self.inside.pop();
        if apart && self.returns {
            self.line(&format!("{0} = {0} & !back;", on(at.on)));
            return Ok(true);
        }
        Ok(false)
    }

    fn leave(&mut self, out: bool, at: At) -> Result<bool, String> {
        let (id, apart) = *self.inside.last().ok_or("no loop to leave")?;
        if at.turn || !apart {
            self.line(&format!("break '{}{id};", if out { "l" } else { "b" }));
            return Ok(false);
        }
        if out {
            self.line(&format!("still{id} = still{id} & !{};", on(at.on)));
        }
        self.line(&format!("{} = M8::all(false);", on(at.on)));
        Ok(true)
    }

    fn back(&mut self, value: Option<Ex>, at: At) -> Result<bool, String> {
        let differs = self.w.eight && self.w.d.results.contains(&self.h);
        let v = value.map(|v| self.w.as_wide(self.h, v, differs)).transpose()?;
        let mine = on(at.on);
        if at.all && self.inside.iter().all(|(_, apart)| !apart) {
            self.line(&match (&v, self.returns) {
                (Some(v), true) => format!("return {mine}.pick({v}, answer);"),
                (Some(v), false) => format!("return {v};"),
                (None, _) => "return;".into(),
            });
            return Ok(false);
        }
        if let Some(v) = v.filter(|_| self.answers) {
            self.line(&format!("answer = {mine}.pick({v}, answer);"));
        }
        self.line(&format!("back = back | {mine};"));
        for (id, apart) in self.inside.clone() {
            if apart {
                self.line(&format!("still{id} = still{id} & !{mine};"));
            }
        }
        self.line(&format!("{mine} = M8::all(false);"));
        Ok(true)
    }

    fn store(&mut self, pointer: Ex, value: Ex, at: At) -> Result<(), String> {
        let f = &self.w.p.module.functions[self.h];
        let (base, _) = base_of(f, pointer).ok_or("a place of nothing")?;
        let differs = self.w.eight && self.w.d.base(self.h, base);
        let v = self.w.as_wide(self.h, value, differs)?;
        let (place, lane, after) = self.w.place(self.h, pointer)?;
        let mine = on(at.on);
        let whole = at.all && !self.returns && matches!(base, Base::Local(_));
        let text = match lane {
            Some(i) if after.is_empty() => format!("scatter(&mut {place}, {i}, {mine}, {v});"),
            Some(_) => return Err("a part of a place whose index differs by lane".into()),
            None if differs && !whole => format!("{place} = {mine}.pick({v}, {place});"),
            None => format!("{place} = {v};"),
        };
        self.line(&text);
        Ok(())
    }

    fn call(&mut self, g: Fun, arguments: &[Ex], result: Option<Ex>, at: At) -> Result<(), String> {
        let callee = &self.w.p.module.functions[g];
        let mut args = if self.w.eight { vec![on(at.on)] } else { Vec::new() };
        for (k, (a, of)) in arguments.iter().zip(&callee.arguments).enumerate() {
            args.push(match self.w.p.module.types[of.ty].inner {
                TypeInner::Pointer { .. } => format!("&mut {}", self.w.place(self.h, *a)?.0),
                _ => self.w.as_wide(self.h, *a, self.w.eight && self.w.d.arguments.contains(&(g, k as u32)))?,
            });
        }
        let name = callee.name.as_deref().ok_or("no name")?;
        let into = result.map(|r| format!("let e{} = ", r.index())).unwrap_or_default();
        self.line(&format!("{into}self.{name}({});", args.join(", ")));
        Ok(())
    }
}
