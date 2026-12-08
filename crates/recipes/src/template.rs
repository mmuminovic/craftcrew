//! Templates in a recipe's texts: `{{vars.<name>}}`, `{{steps.<id>.output}}` (a step's final
//! text), `{{steps.<id>.files}}` (the files it made, one per line), `{{steps.<id>.folder}}` (the
//! folder its files are in), `{{app}}` (the app of a `foreach` over apps), `{{item}}` (the value
//! of a `foreach`; of one over files the file's whole path), `{{item.name}}` and `{{item.stem}}`
//! (its file name with and without the extension), `{{index}}` (which instance of the `foreach`
//! it is, from 1) and `{{workspace}}` (`~/CraftCrew`, absolute: apps need whole paths). Spaces
//! inside the braces are allowed (`{{ app }}`); anything else in braces is an error.

/// What a template refers to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ref {
    Var(String),
    Output(String),
    Files(String),
    /// The folder a step's files are in.
    Folder(String),
    App,
    Item,
    /// The item as a file: its name.
    ItemName,
    /// Its name without the extension.
    ItemStem,
    /// Which instance of the `foreach`, from 1.
    Index,
    Workspace,
}

impl Ref {
    /// As written, `{{steps.retouch.output}}`.
    pub fn text(&self) -> String {
        match self {
            Ref::Var(name) => format!("{{{{vars.{name}}}}}"),
            Ref::Output(id) => format!("{{{{steps.{id}.output}}}}"),
            Ref::Files(id) => format!("{{{{steps.{id}.files}}}}"),
            Ref::Folder(id) => format!("{{{{steps.{id}.folder}}}}"),
            Ref::App => "{{app}}".to_owned(),
            Ref::Item => "{{item}}".to_owned(),
            Ref::ItemName => "{{item.name}}".to_owned(),
            Ref::ItemStem => "{{item.stem}}".to_owned(),
            Ref::Index => "{{index}}".to_owned(),
            Ref::Workspace => "{{workspace}}".to_owned(),
        }
    }

    /// One of the instance of a `foreach` over values or files.
    pub fn of_item(&self) -> bool {
        matches!(self, Ref::Item | Ref::ItemName | Ref::ItemStem | Ref::Index)
    }

    /// The step it reads from.
    pub fn step(&self) -> Option<&str> {
        match self {
            Ref::Output(id) | Ref::Files(id) | Ref::Folder(id) => Some(id),
            Ref::Var(_) | Ref::App | Ref::Item | Ref::ItemName | Ref::ItemStem | Ref::Index | Ref::Workspace => None,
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

/// A template that could not be read: why (for people), and its byte offset in the text.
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
        "item.name" => return Ok(Ref::ItemName),
        "item.stem" => return Ok(Ref::ItemStem),
        "index" => return Ok(Ref::Index),
        "workspace" => return Ok(Ref::Workspace),
        _ => {}
    }
    let parts: Vec<&str> = expr.split('.').collect();
    match parts.as_slice() {
        ["vars", name] if name_ok(name) => Ok(Ref::Var((*name).to_owned())),
        ["steps", id, "output"] if name_ok(id) => Ok(Ref::Output((*id).to_owned())),
        ["steps", id, "files"] if name_ok(id) => Ok(Ref::Files((*id).to_owned())),
        ["steps", id, "folder"] if name_ok(id) => Ok(Ref::Folder((*id).to_owned())),
        ["steps", id, other] if name_ok(id) => Err(format!("`{{{{{expr}}}}}`: a step has only `output`, `files` and `folder`, not `{other}`")),
        ["item", other] => Err(format!("`{{{{{expr}}}}}`: an item has only `name` and `stem`, not `{other}`")),
        _ => Err(format!(
            "`{{{{{expr}}}}}` is not a known template (there are `{{{{vars.<name>}}}}`, `{{{{steps.<id>.output}}}}`, `{{{{steps.<id>.files}}}}`, `{{{{steps.<id>.folder}}}}`, `{{{{app}}}}`, `{{{{item}}}}`, `{{{{item.name}}}}`, `{{{{item.stem}}}}`, `{{{{index}}}}` and `{{{{workspace}}}}`)"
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
            return Err(TemplateError { message: "`{{` without `}}`".into(), offset: offset + start });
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
                None => return Err(format!("{} has no value", r.text())),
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
        let parts = parse("Process {{ vars.photo }} from {{steps.develop.files}} in {{app}}.").unwrap();
        assert_eq!(
            parts,
            [
                Part::Text("Process "),
                Part::Ref(Ref::Var("photo".into()), 8),
                Part::Text(" from "),
                Part::Ref(Ref::Files("develop".into()), 30),
                Part::Text(" in "),
                Part::Ref(Ref::App, 57),
                Part::Text("."),
            ]
        );
        assert_eq!(parse("no templates").unwrap(), [Part::Text("no templates")]);
        assert_eq!(refs("{{steps.a.output}}{{steps.a.output}}").unwrap().len(), 2);
        assert!(parse("{{vars.x").unwrap_err().message.contains("without `}}`"));
        assert!(parse("{{steps.a.result}}").unwrap_err().message.contains("only `output`, `files` and `folder`"));
        assert!(parse("{{item.size}}").unwrap_err().message.contains("only `name` and `stem`"));
        let of_files: Vec<Ref> =
            refs("{{steps.cut.folder}}/{{item.stem}}_{{ index }}.mp4 {{item.name}}").unwrap().into_iter().map(|(r, _)| r).collect();
        assert_eq!(of_files, [Ref::Folder("cut".into()), Ref::ItemStem, Ref::Index, Ref::ItemName]);
        assert!(of_files.iter().skip(1).all(Ref::of_item) && of_files[0].step() == Some("cut"));
        let e = parse("ab {{something}}").unwrap_err();
        assert!(e.message.contains("is not a known template") && e.offset == 3, "{e:?}");
        assert!(parse("{{vars.}}").is_err());
    }

    #[test]
    fn templates_are_filled_in() {
        let value = |r: &Ref| match r {
            Ref::Var(n) if n == "photo" => Some("concert.jpg".to_owned()),
            Ref::App => Some("photocraft".to_owned()),
            _ => None,
        };
        assert_eq!(render("{{vars.photo}} in {{ app }}", value).unwrap(), "concert.jpg in photocraft");
        assert_eq!(render("{{steps.x.output}}", value).unwrap_err(), "{{steps.x.output}} has no value");
        assert_eq!(Ref::Output("x".into()).text(), "{{steps.x.output}}");
    }
}
