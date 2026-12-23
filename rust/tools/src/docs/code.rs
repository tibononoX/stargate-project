use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::{TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::tree::Tree;

pub struct Fun {
    pub name: String,
    pub line: usize,
    pub lines: usize,
    pub arguments: usize,
}

/// What a file holds, as the checks ask for it.
#[derive(Default)]
pub struct File {
    pub lines: usize,
    pub funs: Vec<Fun>,
    pub structs: Vec<(String, usize)>,
    /// What others may use of it, as written.
    pub door: Vec<String>,
    pub statics: Vec<String>,
    pub tests: Vec<String>,
    /// The paths it names that start at a crate.
    pub uses: BTreeSet<Vec<String>>,
}

pub struct Code {
    pub files: BTreeMap<String, File>,
    pub names: BTreeSet<String>,
}

impl Code {
    pub fn read(tree: &Tree) -> Result<Code, String> {
        let mut code = Code { files: BTreeMap::new(), names: BTreeSet::new() };
        for (path, text) in tree.sources() {
            let mut f = File { lines: text.lines().count(), ..File::default() };
            if path.ends_with(".rs") {
                let all = syn::parse_file(text).map_err(|e| format!("{path}:{}: {e}", e.span().start().line))?;
                names_of(all.to_token_stream(), &mut code.names);
                Reader { f: &mut f, inside: false }.visit_file(&all);
            } else {
                for w in text.split(|c: char| !c.is_alphanumeric() && c != '_') {
                    code.names.insert(w.into());
                }
                if path.ends_with(".wgsl") {
                    f.funs = shader_funs(text);
                } else {
                    f.tests = text.lines().filter_map(|l| l.strip_prefix("test('").and_then(|l| l.split("',").next())).map(String::from).collect();
                }
            }
            code.files.insert(path.into(), f);
        }
        Ok(code)
    }

    /// The sum of what some files let others use.
    pub fn door(&self, files: &[String]) -> String {
        let mut all: Vec<&str> = files.iter().filter_map(|f| self.files.get(f)).flat_map(|f| &f.door).map(String::as_str).collect();
        all.sort_unstable();
        let sum = all.iter().flat_map(|s| s.bytes().chain([0])).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        format!("{:08x}", (sum ^ (sum >> 32)) as u32)
    }
}

fn names_of(tokens: TokenStream, into: &mut BTreeSet<String>) {
    for t in tokens {
        match t {
            TokenTree::Ident(i) => drop(into.insert(i.to_string())),
            TokenTree::Group(g) => names_of(g.stream(), into),
            _ => {}
        }
    }
}

fn shader_funs(text: &str) -> Vec<Fun> {
    let Ok(library) = make::join::Library::of([("it".to_string(), text.lines().filter(|l| !l.starts_with("//!")).collect::<Vec<_>>().join("\n"))]) else { return Vec::new() };
    let items = library.modules.into_values().flat_map(|m| m.items);
    items.filter(|i| i.text.contains("fn ")).map(|i| Fun { name: i.name, line: i.line, lines: i.text.lines().count(), arguments: 0 }).collect()
}

struct Reader<'a> {
    f: &'a mut File,
    /// In a test module, or in a private one.
    inside: bool,
}

fn is_test(a: &[syn::Attribute]) -> bool {
    a.iter().any(|a| a.path().is_ident("test") || (a.path().is_ident("cfg") && a.to_token_stream().to_string().contains("test")))
}

impl Reader<'_> {
    fn fun(&mut self, sig: &syn::Signature, whole: proc_macro2::Span) {
        let (from, to) = (sig.span().start().line, whole.end().line);
        self.f.funs.push(Fun { name: sig.ident.to_string(), line: from, lines: to + 1 - from, arguments: sig.inputs.len() });
    }
    fn offer(&mut self, vis: &syn::Visibility, what: TokenStream) {
        if matches!(vis, syn::Visibility::Public(_)) && !self.inside {
            self.f.door.push(what.to_string());
        }
    }
    fn path(&mut self, mut at: Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                at.push(p.ident.to_string());
                self.path(at, &p.tree);
            }
            syn::UseTree::Name(n) => {
                at.push(n.ident.to_string());
                self.f.uses.insert(at);
            }
            syn::UseTree::Rename(n) => {
                at.push(n.ident.to_string());
                self.f.uses.insert(at);
            }
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| self.path(at.clone(), t)),
            _ => drop(self.f.uses.insert(at)),
        }
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        if i.attrs.iter().any(|a| a.path().is_ident("test")) {
            self.f.tests.push(i.sig.ident.to_string());
        }
        self.fun(&i.sig, i.span());
        let sig = &i.sig;
        self.offer(&i.vis, quote!(#sig));
        syn::visit::visit_item_fn(self, i);
    }
    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        self.fun(&i.sig, i.span());
        syn::visit::visit_impl_item_fn(self, i);
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let of = &i.self_ty;
        if let Some((what, _)) = &i.trait_ {
            self.offer(&syn::parse_quote!(pub), quote!(#what for #of));
        }
        for m in &i.items {
            if let syn::ImplItem::Fn(f) = m {
                let sig = &f.sig;
                self.offer(&f.vis, quote!(#of #sig));
            }
        }
        syn::visit::visit_item_impl(self, i);
    }
    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        self.f.structs.push((i.ident.to_string(), i.fields.len()));
        let (name, given) = (&i.ident, &i.generics);
        let shown = i.fields.iter().filter(|f| matches!(f.vis, syn::Visibility::Public(_))).map(|f| {
            let (name, ty) = (&f.ident, &f.ty);
            quote!(#name #ty)
        });
        self.offer(&i.vis, quote!(struct #name #given #(#shown),*));
    }
    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        let (name, given, kinds) = (&i.ident, &i.generics, i.variants.iter().map(|v| (&v.ident, &v.fields)));
        let kinds = kinds.map(|(i, f)| quote!(#i #f));
        self.offer(&i.vis, quote!(enum #name #given #(#kinds),*));
    }
    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        let name = &i.ident;
        let asked = i.items.iter().filter_map(|t| if let syn::TraitItem::Fn(f) = t { Some(&f.sig) } else { None });
        self.offer(&i.vis, quote!(trait #name #(#asked);*));
        syn::visit::visit_item_trait(self, i);
    }
    fn visit_item_const(&mut self, i: &'ast syn::ItemConst) {
        let (name, ty) = (&i.ident, &i.ty);
        self.offer(&i.vis, quote!(const #name #ty));
        syn::visit::visit_item_const(self, i);
    }
    fn visit_item_type(&mut self, i: &'ast syn::ItemType) {
        let (name, ty) = (&i.ident, &i.ty);
        self.offer(&i.vis, quote!(type #name #ty));
    }
    fn visit_item_static(&mut self, i: &'ast syn::ItemStatic) {
        let ty = i.ty.to_token_stream().to_string();
        let changes = ["Cell", "Mutex", "RwLock", "Once", "Lazy", "Atomic"].iter().any(|w| ty.contains(w)) || !matches!(i.mutability, syn::StaticMutability::None);
        if changes && !self.inside {
            self.f.statics.push(i.ident.to_string());
        }
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if m.path.segments.last().is_some_and(|s| s.ident == "thread_local") && !self.inside {
            self.f.statics.push("thread_local!".into());
        }
    }
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        let was = self.inside;
        self.inside |= is_test(&i.attrs) || (i.content.is_some() && !matches!(i.vis, syn::Visibility::Public(_)));
        if matches!(i.vis, syn::Visibility::Public(_)) {
            let name = &i.ident;
            self.offer(&i.vis, quote!(mod #name));
        }
        syn::visit::visit_item_mod(self, i);
        self.inside = was;
    }
    fn visit_item_use(&mut self, i: &'ast syn::ItemUse) {
        self.path(Vec::new(), &i.tree);
        let tree = &i.tree;
        self.offer(&i.vis, quote!(use #tree));
    }
    fn visit_path(&mut self, p: &'ast syn::Path) {
        if p.segments.len() > 1 {
            self.f.uses.insert(p.segments.iter().map(|s| s.ident.to_string()).collect());
        }
        syn::visit::visit_path(self, p);
    }
}
