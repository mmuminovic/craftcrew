//! Templates in a recipe's texts: `{{vars.<ime>}}`, `{{steps.<id>.output}}` (a step's final
//! text), `{{steps.<id>.files}}` (the files it made, one per line), `{{app}}` (the app of a
//! `foreach` over apps), `{{item}}` (the value of a `foreach`) and `{{workspace}}` (`~/Orkestar`,
//! absolute: apps need whole paths). Spaces inside the braces are allowed (`{{ app }}`); anything else in braces is
//! an error.

/// What a template refers to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ref {
    Var(String),
    Output(String),
    Files(String),
    App,
    Item,
    Workspace,
}

impl Ref {
    /// As written, `{{steps.retus.output}}`.
    pub fn text(&self) -> String {
        match self {
            Ref::Var(name) => format!("{{{{vars.{name}}}}}"),
            Ref::Output(id) => format!("{{{{steps.{id}.output}}}}"),
            Ref::Files(id) => format!("{{{{steps.{id}.files}}}}"),
            Ref::App => "{{app}}".to_owned(),
            Ref::Item => "{{item}}".to_owned(),
            Ref::Workspace => "{{workspace}}".to_owned(),
        }
    }

    /// The step it reads from.
    pub fn step(&self) -> Option<&str> {
        match self {
            Ref::Output(id) | Ref::Files(id) => Some(id),
            Ref::Var(_) | Ref::App | Ref::Item | Ref::Workspace => None,
        }
    }
}

/// One piece of a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part<'a> {
    Text(&'a str),
    /// A template and its byte offset in the text.
    Ref(Ref, usize),
}

/// A template that could not be read: why (Serbian), and its byte offset in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateError {
    pub message: String,
    pub offset: usize,
}

fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn reference(inner: &str) -> Result<Ref, String> {
    let expr = inner.trim();
    match expr {
        "app" => return Ok(Ref::App),
        "item" => return Ok(Ref::Item),
        "workspace" => return Ok(Ref::Workspace),
        _ => {}
    }
    let parts: Vec<&str> = expr.split('.').collect();
    match parts.as_slice() {
        ["vars", name] if name_ok(name) => Ok(Ref::Var((*name).to_owned())),
        ["steps", id, "output"] if name_ok(id) => Ok(Ref::Output((*id).to_owned())),
        ["steps", id, "files"] if name_ok(id) => Ok(Ref::Files((*id).to_owned())),
        ["steps", id, other] if name_ok(id) => Err(format!("`{{{{{expr}}}}}`: korak ima samo `output` i `files`, ne `{other}`")),
        _ => Err(format!(
            "`{{{{{expr}}}}}` nije poznat šablon (postoje `{{{{vars.<ime>}}}}`, `{{{{steps.<id>.output}}}}`, `{{{{steps.<id>.files}}}}`, `{{{{app}}}}`, `{{{{item}}}}` i `{{{{workspace}}}}`)"
        )),
    }
}

/// `text` cut into plain text and templates.
pub fn parse(text: &str) -> Result<Vec<Part<'_>>, TemplateError> {
    let mut parts = Vec::new();
    let mut rest = text;
    let mut offset = 0;
    while let Some(start) = rest.find("{{") {
        if start > 0 {
            parts.push(Part::Text(rest.get(..start).unwrap_or_default()));
        }
        let after = rest.get(start + 2..).unwrap_or_default();
        let Some(end) = after.find("}}") else {
            return Err(TemplateError { message: "`{{` bez `}}`".into(), offset: offset + start });
        };
        let inner = after.get(..end).unwrap_or_default();
        let r = reference(inner).map_err(|message| TemplateError { message, offset: offset + start })?;
        parts.push(Part::Ref(r, offset + start));
        let consumed = start + 2 + end + 2;
        rest = rest.get(consumed..).unwrap_or_default();
        offset += consumed;
    }
    if !rest.is_empty() {
        parts.push(Part::Text(rest));
    }
    Ok(parts)
}

/// The templates of `text`, with their offsets.
pub fn refs(text: &str) -> Result<Vec<(Ref, usize)>, TemplateError> {
    Ok(parse(text)?
        .into_iter()
        .filter_map(|p| match p {
            Part::Ref(r, at) => Some((r, at)),
            Part::Text(_) => None,
        })
        .collect())
}

/// `text` with every template replaced by what `value` says; one it has no value for is an error.
pub fn render(text: &str, value: impl Fn(&Ref) -> Option<String>) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    for part in parse(text).map_err(|e| e.message)? {
        match part {
            Part::Text(t) => out.push_str(t),
            Part::Ref(r, _) => match value(&r) {
                Some(v) => out.push_str(&v),
                None => return Err(format!("{} nema vrednost", r.text())),
            },
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_are_read() {
        let parts = parse("Obradi {{ vars.foto }} iz {{steps.razvij.files}} u {{app}}.").unwrap();
        assert_eq!(
            parts,
            [
                Part::Text("Obradi "),
                Part::Ref(Ref::Var("foto".into()), 7),
                Part::Text(" iz "),
                Part::Ref(Ref::Files("razvij".into()), 26),
                Part::Text(" u "),
                Part::Ref(Ref::App, 51),
                Part::Text("."),
            ]
        );
        assert_eq!(parse("bez šablona").unwrap(), [Part::Text("bez šablona")]);
        assert_eq!(refs("{{steps.a.output}}{{steps.a.output}}").unwrap().len(), 2);
        assert!(parse("{{vars.x").unwrap_err().message.contains("bez `}}`"));
        assert!(parse("{{steps.a.izlaz}}").unwrap_err().message.contains("samo `output` i `files`"));
        let e = parse("ab {{nesto}}").unwrap_err();
        assert!(e.message.contains("nije poznat šablon") && e.offset == 3, "{e:?}");
        assert!(parse("{{vars.}}").is_err());
    }

    #[test]
    fn templates_are_filled_in() {
        let value = |r: &Ref| match r {
            Ref::Var(n) if n == "foto" => Some("koncert.jpg".to_owned()),
            Ref::App => Some("photocraft".to_owned()),
            _ => None,
        };
        assert_eq!(render("{{vars.foto}} u {{ app }}", value).unwrap(), "koncert.jpg u photocraft");
        assert_eq!(render("{{steps.x.output}}", value).unwrap_err(), "{{steps.x.output}} nema vrednost");
        assert_eq!(Ref::Output("x".into()).text(), "{{steps.x.output}}");
    }
}
