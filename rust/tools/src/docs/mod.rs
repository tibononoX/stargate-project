pub mod code;
pub mod laws;
pub mod limits;
pub mod made;
pub mod pages;
#[cfg(test)]
mod tests;

use crate::tree::Tree;
use code::Code;

/// Everything that must be true of the docs and of the code they tell of; what is not, all at once.
pub fn checked(tree: &Tree) -> Result<String, String> {
    let code = Code::read(tree)?;
    let mut wrong = Vec::new();
    let mut said = Vec::new();
    pages::check(tree, &code, &mut wrong);
    limits::check(tree, &code, &mut wrong, &mut said);
    laws::check(tree, &code, &mut wrong);
    made::check(tree, &mut wrong);
    if wrong.is_empty() {
        said.push(format!("the docs hold: {} pages, {} files", tree.pages().count(), tree.sources().count()));
        Ok(said.join("\n"))
    } else {
        Err(format!("{}\n{} things to put right", wrong.join("\n"), wrong.len()))
    }
}

pub fn door_of(tree: &Tree, page: &str) -> Result<String, String> {
    let code = Code::read(tree)?;
    let path = format!("docs/systems/{page}.md");
    let text = tree.files.get(&path).ok_or(format!("no {path}"))?;
    Ok(code.door(&pages::owned(tree, text)))
}
