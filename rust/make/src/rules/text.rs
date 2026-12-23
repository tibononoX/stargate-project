use naga::{BinaryOperator as B, Expression as E, Function, Handle, Literal, MathFunction as M, ScalarKind as K, TypeInner, UnaryOperator as U};

use super::same::{Ex, Fun, base_of};
use super::{Writer, type_text};
use crate::wgsl::Parsed;

type Text = Result<String, String>;
const PARTS: [&str; 4] = ["x", "y", "z", "w"];

fn literal(l: Literal) -> Text {
    Ok(match l {
        Literal::F32(v) if v.is_finite() && v.is_sign_negative() => format!("({v:?}_f32)"),
        Literal::F32(v) if v.is_finite() => format!("{v:?}_f32"),
        Literal::I32(v) if v < 0 => format!("({v}_i32)"),
        Literal::I32(v) => format!("{v}_i32"),
        Literal::U32(v) => format!("{v}_u32"),
        Literal::Bool(v) => v.to_string(),
        other => return Err(format!("the number {other:?}")),
    })
}

/// Parts made one value; a vector made of smaller ones has each one's own parts.
fn composed(p: &Parsed, ty: Handle<naga::Type>, parts: &[(String, TypeInner)], wide: bool) -> Text {
    let list = || parts.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>().join(", ");
    Ok(match &p.module.types[ty].inner {
        TypeInner::Vector { size, .. } => {
            let mut flat = Vec::new();
            for (text, t) in parts {
                match t {
                    TypeInner::Vector { size, .. } => flat.extend(PARTS[..*size as usize].iter().map(|n| format!("{text}.{n}"))),
                    _ => flat.push(text.clone()),
                }
            }
            vector(*size as usize, |k| flat[k].clone())
        }
        TypeInner::Matrix { .. } => format!("M3 {{ c: [{}] }}", list()),
        TypeInner::Array { .. } => format!("[{}]", list()),
        TypeInner::Struct { members, .. } => {
            let each = members.iter().zip(parts).map(|(m, (v, _))| format!("{}: {v}", m.name.as_deref().unwrap_or("?")));
            format!("{} {{ {} }}", super::type_text(p, ty, wide)?, each.collect::<Vec<_>>().join(", "))
        }
        other => return Err(format!("made of parts: {other:?}")),
    })
}
fn vector(size: usize, f: impl Fn(usize) -> String) -> String {
    let list: Vec<String> = (0..size).map(|k| format!("{}: {}", PARTS[k], f(k))).collect();
    format!("V{size} {{ {} }}", list.join(", "))
}

pub fn constant(p: &Parsed, e: Ex) -> Text {
    constant_in(p, &p.module.global_expressions, e).map(|(t, _)| t)
}
pub fn local_constant(p: &Parsed, f: &Function, e: Ex) -> Text {
    constant_in(p, &f.expressions, e).map(|(t, _)| t)
}
fn constant_in(p: &Parsed, of: &naga::Arena<naga::Expression>, e: Ex) -> Result<(String, TypeInner), String> {
    let inner = |t: Handle<naga::Type>| p.module.types[t].inner.clone();
    Ok(match &of[e] {
        E::Literal(l) => (literal(*l)?, TypeInner::Scalar(l.scalar())),
        E::Constant(c) => {
            let c = &p.module.constants[*c];
            match &c.name {
                Some(name) if !matches!(inner(c.ty), TypeInner::Scalar(_)) => (name.clone(), inner(c.ty)),
                _ => constant_in(p, &p.module.global_expressions, c.init)?,
            }
        }
        E::Compose { ty, components } => {
            let parts = components.iter().map(|c| constant_in(p, of, *c)).collect::<Result<Vec<_>, _>>()?;
            (composed(p, *ty, &parts, false)?, inner(*ty))
        }
        E::Splat { size, value } => {
            let (v, t) = constant_in(p, of, *value)?;
            let scalar = t.scalar().ok_or("laid out from no number")?;
            (vector(*size as usize, |_| v.clone()), TypeInner::Vector { size: *size, scalar })
        }
        E::ZeroValue(t) => ("Default::default()".into(), inner(*t)),
        other => return Err(format!("not a constant: {other:?}")),
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    One,
    Many,
    Matrix,
}

impl Writer<'_> {
    pub(super) fn inner(&self, h: Fun, e: Ex) -> &TypeInner {
        self.p.info[h][e].ty.inner_with(&self.p.module.types)
    }
    pub(super) fn differs(&self, h: Fun, e: Ex) -> bool {
        self.eight && self.d.value(h, &self.p.module.functions[h], e)
    }
    fn shape(&self, h: Fun, e: Ex) -> (Shape, K) {
        match self.inner(h, e) {
            TypeInner::Scalar(s) => (Shape::One, s.kind),
            TypeInner::Vector { scalar, .. } => (Shape::Many, scalar.kind),
            TypeInner::Matrix { scalar, .. } => (Shape::Matrix, scalar.kind),
            _ => (Shape::One, K::Bool),
        }
    }

    /// A value where it is used: its own name if it was worked out, else its text.
    pub(super) fn value(&self, h: Fun, e: Ex) -> Text {
        let f = &self.p.module.functions[h];
        Ok(match &f.expressions[e] {
            E::Literal(l) => literal(*l)?,
            E::ZeroValue(t) => self.zero(*t, false)?,
            E::Constant(_) => local_constant(self.p, f, e)?,
            E::FunctionArgument(k) => format!("a{k}"),
            _ => format!("e{}", e.index()),
        })
    }
    /// The same, told to the eight where `differs` asks for it.
    pub(super) fn as_wide(&self, h: Fun, e: Ex, differs: bool) -> Text {
        let v = self.value(h, e)?;
        Ok(if differs && !self.differs(h, e) { format!("({v}).wide()") } else { v })
    }

    /// How an expression is worked out.
    pub(super) fn worked(&self, h: Fun, e: Ex) -> Text {
        let w = self.differs(h, e);
        let a = |x: Ex| self.as_wide(h, x, w);
        Ok(match &self.p.module.functions[h].expressions[e] {
            E::Load { pointer } => self.read(h, *pointer)?,
            E::Compose { ty, components } => {
                let parts = components.iter().map(|c| Ok((a(*c)?, self.inner(h, *c).clone()))).collect::<Result<Vec<_>, String>>()?;
                composed(self.p, *ty, &parts, w)?
            }
            E::Splat { size, value } => format!("V{}::all({})", *size as u8, a(*value)?),
            E::Swizzle { size, vector: v, pattern } => {
                let v = a(*v)?;
                vector(*size as usize, |k| format!("{v}.{}", PARTS[pattern[k] as usize]))
            }
            E::AccessIndex { base, index } => format!("{}{}", a(*base)?, self.part(self.inner(h, *base), *index)?),
            E::Access { base, index } => {
                let list = if matches!(self.inner(h, *base), TypeInner::Matrix { .. }) { format!("{}.c", a(*base)?) } else { a(*base)? };
                let i = self.value(h, *index)?;
                if self.differs(h, *index) { format!("lane_of(&{list}, {i})") } else { format!("{list}[at({i}, {list}.len())]") }
            }
            E::Unary { op, expr } => self.unary(h, *op, *expr, w)?,
            E::Binary { op, left, right } => self.binary(h, *op, *left, *right, w)?,
            E::Select { condition, accept, reject } => self.select(h, *condition, &a(*accept)?, &a(*reject)?)?,
            E::Relational { fun, argument } => self.relation(h, *fun, *argument, &a(*argument)?)?,
            E::Math { fun, arg, arg1, arg2, .. } => self.math(h, *fun, [Some(*arg), *arg1, *arg2], w)?,
            E::As { expr, target } => {
                let (shape, from) = self.shape(h, *expr);
                over(shape, &a(*expr)?, cast(from, target.kind, w)?)
            }
            E::Bitcast { expr, ty } => {
                let (shape, from) = self.shape(h, *expr);
                let to = self.p.module.types[*ty].inner.scalar_kind().ok_or("bits of no number")?;
                over(shape, &a(*expr)?, bits(from, to))
            }
            other => return Err(format!("a rule cannot hold {other:?}")),
        })
    }

    fn part(&self, of: &TypeInner, index: u32) -> Text {
        Ok(match of {
            TypeInner::Vector { .. } | TypeInner::ValuePointer { .. } => format!(".{}", PARTS[index as usize]),
            TypeInner::Matrix { .. } => format!(".c[{index}]"),
            TypeInner::Array { .. } => format!("[{index}]"),
            TypeInner::Struct { members, .. } => format!(".{}", members[index as usize].name.as_deref().ok_or("a part without a name")?),
            TypeInner::Pointer { base, .. } => return self.part(&self.p.module.types[*base].inner, index),
            other => return Err(format!("a part of {other:?}")),
        })
    }
    fn is_matrix(&self, of: &TypeInner) -> bool {
        matches!(of, TypeInner::Pointer { base, .. } if matches!(self.p.module.types[*base].inner, TypeInner::Matrix { .. }))
    }

    /// How many parts a place has.
    fn many(&self, of: &TypeInner) -> Option<u32> {
        let TypeInner::Pointer { base, .. } = of else { return None };
        match &self.p.module.types[*base].inner {
            TypeInner::Array { size: naga::ArraySize::Constant(n), .. } => Some(n.get()),
            TypeInner::Vector { size, .. } => Some(*size as u32),
            TypeInner::Matrix { columns, .. } => Some(*columns as u32),
            _ => None,
        }
    }
    /// Whether a place's parts are laid out as a block's are, each vector of three with a hole after it (`Pad`): a list of them, or a matrix, that is given.
    fn padded(&self, h: Fun, place: Ex) -> bool {
        let f = &self.p.module.functions[h];
        let given = matches!(base_of(f, place), Some((super::same::Base::Global(g), _)) if matches!(self.p.module.global_variables[g].space, naga::AddressSpace::Uniform | naga::AddressSpace::Storage { .. }));
        let three = |t: &TypeInner| matches!(t, TypeInner::Vector { size: naga::VectorSize::Tri, .. });
        given
            && match self.inner(h, place) {
                TypeInner::Pointer { base, .. } => match &self.p.module.types[*base].inner {
                    TypeInner::Array { base, .. } => three(&self.p.module.types[*base].inner),
                    TypeInner::Matrix { rows: naga::VectorSize::Tri, .. } => true,
                    _ => false,
                },
                _ => false,
            }
    }

    /// A place's text, up to the first index that differs by lane, that index, and what follows it.
    pub(super) fn place(&self, h: Fun, pointer: Ex) -> Result<(String, Option<String>, String), String> {
        Ok(match &self.p.module.functions[h].expressions[pointer] {
            E::LocalVariable(v) => (format!("l{}", v.index()), None, String::new()),
            E::GlobalVariable(g) => (format!("self.{}", self.p.module.global_variables[*g].name.as_deref().unwrap_or("?")), None, String::new()),
            E::FunctionArgument(k) => (format!("(*a{k})"), None, String::new()),
            E::AccessIndex { base, index } => {
                let (text, lane, after) = self.place(h, *base)?;
                let part = if self.padded(h, *base) { format!("[{index}].v") } else { self.part(self.inner(h, *base), *index)? };
                if lane.is_some() { (text, lane, after + &part) } else { (text + &part, None, after) }
            }
            E::Access { base, index } => {
                let (mut text, lane, mut after) = self.place(h, *base)?;
                let hole = if self.padded(h, *base) { ".v" } else { "" };
                if hole.is_empty() && self.is_matrix(self.inner(h, *base)) {
                    if lane.is_some() { after += ".c" } else { text += ".c" }
                }
                let i = self.value(h, *index)?;
                match (self.differs(h, *index), lane) {
                    (true, Some(_)) => return Err("two indices that differ by lane in one place".into()),
                    (true, None) => (text, Some(i), after + hole),
                    (false, Some(l)) => {
                        let most = self.many(self.inner(h, *base)).ok_or("a list without an end")?;
                        (text, Some(l), format!("{after}[at({i}, {most})]{hole}"))
                    }
                    (false, None) => {
                        let most = self.many(self.inner(h, *base)).map_or(format!("{text}.len()"), |n| n.to_string());
                        (format!("{text}[at({i}, {most})]{hole}"), None, after)
                    }
                }
            }
            other => return Err(format!("a place: {other:?}")),
        })
    }

    fn read(&self, h: Fun, pointer: Ex) -> Text {
        let (text, lane, after) = self.place(h, pointer)?;
        let Some(i) = lane else {
            let whole = self.padded(h, pointer) && self.is_matrix(self.inner(h, pointer));
            return Ok(if whole { format!("m3(&{text})") } else { text });
        };
        let (base, _) = base_of(&self.p.module.functions[h], pointer).ok_or("a place of nothing")?;
        if self.d.base(h, base) {
            return Ok(format!("lane_of(&{text}, {i}){after}"));
        }
        let t = match self.inner(h, pointer) {
            TypeInner::Pointer { base, .. } => type_text(self.p, *base, false)?,
            TypeInner::ValuePointer { size: None, scalar, .. } => super::kind(*scalar, false)?.into(),
            TypeInner::ValuePointer { size: Some(n), scalar, .. } => format!("V{}<{}>", *n as u8, super::kind(*scalar, false)?),
            other => return Err(format!("read through {other:?}")),
        };
        Ok(format!("{{ let i = {i}.array(); let from = &{text}; <{t} as Wide>::lanes(|k| from[(i[k].max(0) as usize).min(from.len() - 1)]{after}) }}"))
    }

    fn unary(&self, h: Fun, op: U, x: Ex, w: bool) -> Text {
        let v = self.as_wide(h, x, w)?;
        let (shape, k) = self.shape(h, x);
        Ok(match (op, k) {
            (U::Negate, K::Sint) => over(shape, &v, if w { ".times(I8::all(-1))" } else { ".times(-1)" }),
            (U::Negate, _) => format!("-{v}"),
            (U::LogicalNot, _) => format!("!{v}"),
            (U::BitwiseNot, _) if !w => format!("!{v}"),
            (U::BitwiseNot, K::Uint) => format!("{v} ^ U8::all(u32::MAX)"),
            (U::BitwiseNot, _) => format!("{v} ^ I8::all(-1)"),
        })
    }

    fn binary(&self, h: Fun, op: B, l: Ex, r: Ex, w: bool) -> Text {
        let (mut a, mut b) = (self.as_wide(h, l, w)?, self.as_wide(h, r, w)?);
        let ((ls, k), (rs, _)) = (self.shape(h, l), self.shape(h, r));
        if op == B::Multiply && (ls == Shape::Matrix && rs == Shape::One || ls == Shape::One && rs == Shape::Matrix) {
            return Ok(if ls == Shape::One { format!("{b}.scaled({a})") } else { format!("{a}.scaled({b})") });
        }
        if let (Shape::One, TypeInner::Vector { size, .. }) = (ls, self.inner(h, r)) {
            a = format!("V{}::all({a})", *size as u8);
        }
        if let (TypeInner::Vector { size, .. }, Shape::One) = (self.inner(h, l), rs) {
            b = format!("V{}::all({b})", *size as u8);
        }
        let many = ls == Shape::Many || rs == Shape::Many;
        let float = k == K::Float;
        let call = |f: &str, swap: bool, not: bool| {
            let (x, y) = if swap { (&b, &a) } else { (&a, &b) };
            let n = if not { "!" } else { "" };
            if many { format!("{x}.with({y}, |p, q| {n}p.{f}(q))") } else { format!("{n}{x}.{f}({y})") }
        };
        let plain = |o: &str| format!("{a} {o} {b}");
        let (lt, eq) = if float { ("is_lt", "is_eq") } else { ("below", "same") };
        Ok(match op {
            B::Add if float => plain("+"),
            B::Subtract if float => plain("-"),
            B::Multiply if float => plain("*"),
            B::Divide if float => plain("/"),
            B::Add => call("plus", false, false),
            B::Subtract => call("less", false, false),
            B::Multiply => call("times", false, false),
            B::Divide => call("over", false, false),
            B::Modulo if !float => call("rest", false, false),
            B::Modulo => return Err("% of broken numbers: say it with floor".into()),
            B::And | B::LogicalAnd => plain("&"),
            B::InclusiveOr | B::LogicalOr => plain("|"),
            B::ExclusiveOr => plain("^"),
            B::ShiftLeft => plain("<<"),
            B::ShiftRight => plain(">>"),
            B::Equal if k == K::Bool => format!("!({a} ^ {b})"),
            B::NotEqual if k == K::Bool => plain("^"),
            B::Equal => call(eq, false, false),
            B::NotEqual if float => call("is_ne", false, false),
            B::NotEqual => call("same", false, true),
            B::Less => call(lt, false, false),
            B::Greater => call(lt, true, false),
            B::LessEqual if float => call("is_le", false, false),
            B::GreaterEqual if float => call("is_le", true, false),
            B::LessEqual => call("below", true, true),
            B::GreaterEqual => call("below", false, true),
        })
    }

    fn relation(&self, h: Fun, fun: naga::RelationalFunction, e: Ex, v: &str) -> Text {
        let size = if let TypeInner::Vector { size, .. } = self.inner(h, e) { *size as usize } else { return Ok(v.into()) };
        let list: Vec<String> = PARTS[..size].iter().map(|n| format!("{v}.{n}")).collect();
        match fun {
            naga::RelationalFunction::All => Ok(list.join(" & ")),
            naga::RelationalFunction::Any => Ok(list.join(" | ")),
            other => Err(format!("{other:?}")),
        }
    }

    fn select(&self, h: Fun, c: Ex, yes: &str, no: &str) -> Text {
        let v = self.value(h, c)?;
        Ok(match self.inner(h, c) {
            TypeInner::Vector { size, .. } => vector(*size as usize, |k| format!("{v}.{0}.pick({yes}.{0}, {no}.{0})", PARTS[k])),
            _ => format!("({v}).pick({yes}, {no})"),
        })
    }

    fn math(&self, h: Fun, fun: M, args: [Option<Ex>; 3], w: bool) -> Text {
        let list = args.into_iter().flatten().map(|e| self.as_wide(h, e, w)).collect::<Result<Vec<_>, _>>()?;
        let (shape, k) = self.shape(h, args[0].ok_or("no argument")?);
        let many = shape == Shape::Many;
        let two = |f: &str, a: &str, b: &str| if many { format!("{a}.with({b}, |p, q| p.{f}(q))") } else { format!("{a}.{f}({b})") };
        if k != K::Float {
            return whole_math(fun, k, many, w, &list);
        }
        Ok(match fun {
            M::Abs => over(shape, &list[0], ".size()"),
            M::Min => two("least", &list[0], &list[1]),
            M::Max => two("most", &list[0], &list[1]),
            M::Clamp => two("least", &two("most", &list[0], &list[1]), &list[2]),
            M::Floor => over(shape, &list[0], ".down()"),
            M::Fract => over(shape, &list[0], ".part()"),
            M::Sqrt => over(shape, &list[0], ".root()"),
            M::Sign => over(shape, &list[0], ".sign()"),
            M::Step => two("step", &list[1], &list[0]),
            M::SmoothStep if !many => format!("{}.smooth({}, {})", list[2], list[0], list[1]),
            M::Mix if !many => format!("{}.mixed({}, {})", list[0], list[1], list[2]),
            M::Mix if self.shape(h, args[2].ok_or("no share")?).0 == Shape::One => format!("{{ let t = {}; {}.with({}, |p, q| p.mixed(q, t)) }}", list[2], list[0], list[1]),
            M::Mix => format!("{}.with({}, |p, q| (p, q)).with({}, |(p, q), t| p.mixed(q, t))", list[0], list[1], list[2]),
            M::SmoothStep => format!("{}.with({}, |v, lo| (v, lo)).with({}, |(v, lo), hi| v.smooth(lo, hi))", list[2], list[0], list[1]),
            M::Dot => format!("dot({}, {})", list[0], list[1]),
            M::Cross => format!("cross({}, {})", list[0], list[1]),
            M::Length if many => format!("length({})", list[0]),
            M::Distance if many => format!("length({} - {})", list[0], list[1]),
            M::Normalize => format!("normalize({})", list[0]),
            M::Transpose => format!("transpose({})", list[0]),
            other => return Err(format!("{other:?} is each card's own: a rule uses world/rules/sums.wgsl")),
        })
    }
}

fn whole_math(fun: M, k: K, many: bool, w: bool, list: &[String]) -> Text {
    let (least, most) = match (k, w) {
        (K::Sint, true) => ("I8::least", "I8::most"),
        (K::Sint, false) => ("i32::min", "i32::max"),
        (K::Uint, true) => ("U8::least", "U8::most"),
        (K::Uint, false) => ("u32::min", "u32::max"),
        _ => return Err(format!("{fun:?} of such whole numbers")),
    };
    let two = |f: &str, a: &str, b: &str| if many { format!("{a}.with({b}, {f})") } else { format!("{f}({a}, {b})") };
    Ok(match fun {
        M::Min => two(least, &list[0], &list[1]),
        M::Max => two(most, &list[0], &list[1]),
        // (The smallest whole number is its own opposite, as on the card.)
        M::Abs if k == K::Sint => {
            let of = |v: &str| if w { format!("I8::most({v}, {v}.times(I8::all(-1)))") } else { format!("({v}).wrapping_abs()") };
            if many { format!("{}.map(|p| {})", list[0], of("p")) } else { of(&list[0]) }
        }
        M::Clamp => two(least, &two(most, &list[0], &list[1]), &list[2]),
        _ => return Err(format!("{fun:?} of whole numbers")),
    })
}

fn over(shape: Shape, v: &str, f: &str) -> String {
    if shape == Shape::Many { format!("{v}.map(|p| p{f})") } else { format!("{v}{f}") }
}

fn bits(from: K, to: K) -> &'static str {
    match (from, to) {
        (K::Float, K::Sint) => ".bits_i()",
        (K::Float, K::Uint) => ".bits_u()",
        (_, K::Float) => ".bits_f()",
        (_, K::Sint) => ".signed()",
        _ => ".unsigned()",
    }
}

fn cast(from: K, to: K, w: bool) -> Result<&'static str, String> {
    Ok(match (from, to) {
        (a, b) if a == b => "",
        (K::Float, K::Sint) => ".whole()",
        (K::Float, K::Uint) => ".whole().unsigned()",
        (K::Sint | K::Uint, K::Float) => ".real()",
        (K::Sint, K::Uint) => ".unsigned()",
        (K::Uint, K::Sint) => ".signed()",
        (K::Bool, K::Float) if w => ".pick(F8::all(1.0), F8::all(0.0))",
        (K::Bool, K::Float) => ".pick(1.0_f32, 0.0_f32)",
        (K::Bool, K::Sint) if w => ".pick(I8::all(1), I8::all(0))",
        (K::Bool, K::Sint) => ".pick(1_i32, 0_i32)",
        (a, b) => return Err(format!("{a:?} as {b:?}")),
    })
}
