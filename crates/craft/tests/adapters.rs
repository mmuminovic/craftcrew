//! The transfer adapters of every app, row by row, against `fake-craft`: each action checked
//! against the fake's `engine.commands` (the app's fixture), carried out on its channel, and what
//! the fake received and wrote.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use craftcrew_craft::adapters::{Operation, Plan, adapter, check, run, support};
use craftcrew_craft::capabilities;
use craftcrew_craft::control::ControlClient;
use craftcrew_proto::CraftApp;
use craftcrew_testkit::FakeCraftConfig;
use serde_json::{Value, json};
use std::path::Path;

use CraftApp::*;
use Operation::{Export, ImportOrPlace, NewDoc, Open, SaveAs};

/// What a row expects: the requests in order (an engine command's id, or a method's name) and the
/// file the action writes (its name in the test folder), or that it is unsupported.
enum Expect {
    Does(&'static [&'static str], Option<&'static str>),
    Unsupported(&'static str),
}

use Expect::{Does, Unsupported};

/// `(app, action, format, file name given, expected)`.
const TABLE: &[(CraftApp, Operation, &str, &str, Expect)] = &[
    (VectorCraft, NewDoc, "", "poster", Does(&["file.new"], None)),
    (VectorCraft, Open, "", "logo.svg", Does(&["document.open"], None)),
    (VectorCraft, Export, "svg", "logo", Does(&["document.export"], Some("logo.svg"))),
    (VectorCraft, Export, "pdf", "logo", Does(&["document.export"], Some("logo.pdf"))),
    (VectorCraft, Export, "mp4", "logo", Unsupported("does not export the format \"mp4\"")),
    (VectorCraft, ImportOrPlace, "", "photo.png", Does(&["file.place"], None)),
    (VectorCraft, SaveAs, "", "poster.vectorcraft", Does(&["file.saveAs"], Some("poster.vectorcraft"))),
    (PhotoCraft, NewDoc, "", "photo", Does(&["file.new"], None)),
    (PhotoCraft, Open, "", "photo.jpg", Does(&["app.open"], None)),
    (PhotoCraft, Export, "png", "photo", Does(&["app.save"], Some("photo.png"))),
    (PhotoCraft, Export, "tiff", "photo", Does(&["app.save"], Some("photo.tiff"))),
    (PhotoCraft, ImportOrPlace, "", "logo.svg", Does(&["app.open", "layer.copyToDocument", "document.activate", "file.close"], None)),
    (PhotoCraft, SaveAs, "", "photo.psd", Does(&["app.save"], Some("photo.psd"))),
    (LightCraft, NewDoc, "", "library", Does(&["app.newLibrary"], None)),
    (LightCraft, Open, "", "library", Does(&["app.openLibrary"], None)),
    (LightCraft, Export, "jpg", "image", Does(&["app.export"], Some("image.jpg"))),
    (LightCraft, Export, "dng", "image", Does(&["app.export"], Some("image.dng"))),
    (LightCraft, ImportOrPlace, "", "photo.png", Does(&["library.import"], None)),
    (LightCraft, SaveAs, "", "x", Unsupported("has no saving")),
    (DesignCraft, NewDoc, "", "brochure", Does(&["file.new"], None)),
    (DesignCraft, Open, "", "brochure.designcraft", Does(&["file.open"], None)),
    (DesignCraft, Export, "pdf", "brochure", Does(&["file.exportPdf"], Some("brochure.pdf"))),
    (DesignCraft, Export, "png", "brochure", Does(&["app.export"], Some("brochure.png"))),
    // Not among the fixture's commands: as on a version without it.
    (DesignCraft, Export, "epub", "brochure", Unsupported("has no command `file.exportEpub`")),
    (DesignCraft, ImportOrPlace, "", "logo.svg", Does(&["file.place"], None)),
    (DesignCraft, SaveAs, "", "brochure.designcraft", Does(&["file.saveAs"], Some("brochure.designcraft"))),
    (EffectCraft, NewDoc, "", "intro", Does(&["file.newProject", "comp.new"], None)),
    (EffectCraft, Open, "", "intro.ecproj", Does(&["file.open"], None)),
    (EffectCraft, Export, "png", "frame", Does(&["comp.saveFrameAs"], Some("frame.png"))),
    (EffectCraft, Export, "h264", "intro", Does(&["renderQueue.add", "renderQueue.render"], None)),
    (EffectCraft, Export, "psd", "frame", Unsupported("has no command `comp.saveFrameAsPsd`")),
    (EffectCraft, ImportOrPlace, "", "logo.png", Does(&["file.import"], None)),
    (EffectCraft, SaveAs, "", "intro.ecproj", Does(&["file.saveAs"], Some("intro.ecproj"))),
    (FilmCraft, NewDoc, "", "film", Does(&["file.newProject"], None)),
    (FilmCraft, Open, "", "film.fcproj", Does(&["file.open"], None)),
    (FilmCraft, Export, "png", "frame", Does(&["file.exportFrame"], Some("frame.png"))),
    (FilmCraft, Export, "h264", "film", Does(&["file.exportMedia"], Some("film.mp4"))),
    (FilmCraft, ImportOrPlace, "", "intro.mp4", Does(&["file.import"], None)),
    (FilmCraft, SaveAs, "", "film.fcproj", Does(&["file.saveAs"], Some("film.fcproj"))),
    (FigCraft, NewDoc, "", "landing", Does(&["file.new"], None)),
    (FigCraft, Open, "", "landing.figcraft", Does(&["file.open"], None)),
    (FigCraft, Export, "png", "hero", Does(&["file.export"], Some("hero.png"))),
    (FigCraft, Export, "fig", "landing", Does(&["file.export"], Some("landing.fig"))),
    (FigCraft, Export, "mp4", "landing", Unsupported("does not export the format \"mp4\"")),
    (FigCraft, ImportOrPlace, "", "logo.svg", Does(&["file.import"], None)),
    (FigCraft, SaveAs, "", "landing", Does(&["file.saveAs"], Some("landing.figcraft"))),
    (SoundCraft, NewDoc, "", "promo-music", Does(&["session.new"], None)),
    (SoundCraft, Open, "", "promo-music.scraft", Does(&["session.open"], None)),
    (SoundCraft, Export, "wav", "promo-music", Does(&["file.bounce_mix"], Some("promo-music.wav"))),
    (SoundCraft, Export, "flac", "promo-music", Does(&["file.bounce_mix"], Some("promo-music.flac"))),
    (SoundCraft, Export, "mp3", "promo-music", Unsupported("does not export the format \"mp3\"")),
    (SoundCraft, ImportOrPlace, "", "voice.wav", Does(&["file.import_audio"], None)),
    (SoundCraft, SaveAs, "", "promo-music", Does(&["session.save_as"], Some("promo-music.scraft"))),
    (DeckCraft, NewDoc, "", "pitch", Does(&["file.new", "file.properties"], None)),
    (DeckCraft, Open, "", "pitch.pptx", Does(&["file.open"], None)),
    (DeckCraft, Export, "pdf", "pitch", Does(&["file.export"], Some("pitch.pdf"))),
    (DeckCraft, Export, "pptx", "pitch", Does(&["file.export"], Some("pitch.pptx"))),
    // One image per slide: `pitch1.png`, `pitch2.png`, … in the real app.
    (DeckCraft, Export, "png", "pitch", Does(&["file.export"], None)),
    (DeckCraft, Export, "svg", "pitch", Unsupported("does not export the format \"svg\"")),
    (DeckCraft, ImportOrPlace, "", "logo.png", Does(&["insert.picture"], None)),
    (DeckCraft, ImportOrPlace, "", "promo.mp4", Does(&["insert.video"], None)),
    (DeckCraft, ImportOrPlace, "", "old-deck.pptx", Does(&["slide.reuse"], None)),
    (DeckCraft, SaveAs, "", "pitch", Does(&["file.saveAs"], Some("pitch.deckcraft"))),
    (GridCraft, NewDoc, "", "budget", Does(&["file.new"], None)),
    (GridCraft, Open, "", "budget.xlsx", Does(&["file.open"], None)),
    (GridCraft, Export, "pdf", "budget", Does(&["file.exportPdf"], Some("budget.pdf"))),
    (GridCraft, Export, "csv", "budget", Does(&["file.exportCsv"], Some("budget.csv"))),
    (GridCraft, Export, "png", "budget", Unsupported("does not export the format \"png\"")),
    (GridCraft, ImportOrPlace, "", "logo.png", Does(&["insert.picture"], None)),
    (GridCraft, ImportOrPlace, "", "sales.csv", Does(&["data.getData"], None)),
    (GridCraft, ImportOrPlace, "", "logo.svg", Unsupported("places only PNG and JPEG")),
    (GridCraft, SaveAs, "", "budget", Does(&["file.saveAs"], Some("budget.xlsx"))),
    (WordCraft, NewDoc, "", "proposal", Does(&["file.new"], None)),
    (WordCraft, Open, "", "proposal.docx", Does(&["file.open"], None)),
    (WordCraft, Export, "pdf", "proposal", Does(&["file.exportPdf"], Some("proposal.pdf"))),
    (WordCraft, Export, "png", "proposal", Does(&["file.exportPng"], Some("proposal.png"))),
    (WordCraft, Export, "epub", "proposal", Unsupported("does not export the format \"epub\"")),
    (WordCraft, ImportOrPlace, "", "photo.jpg", Does(&["insert.picture"], None)),
    (WordCraft, ImportOrPlace, "", "notes.md", Does(&["insert.textFromFile"], None)),
    (WordCraft, ImportOrPlace, "", "logo.svg", Unsupported("does not place SVG")),
    (WordCraft, SaveAs, "", "proposal", Does(&["file.saveAs"], Some("proposal.docx"))),
    // Only headless, in a task: no transfer through its window.
    (PdfCraft, NewDoc, "", "brochure", Unsupported("works without its window")),
    (PdfCraft, Open, "", "brochure.pdf", Unsupported("works without its window")),
    (PdfCraft, Export, "png", "brochure", Unsupported("works without its window")),
    (PdfCraft, ImportOrPlace, "", "cover.pdf", Unsupported("works without its window")),
    (PdfCraft, SaveAs, "", "brochure", Unsupported("works without its window")),
    (AniCraft, NewDoc, "", "intro", Unsupported("works without its window")),
    (AniCraft, Open, "", "intro.anicraft", Unsupported("works without its window")),
    (AniCraft, Export, "gif", "intro", Unsupported("works without its window")),
    (AniCraft, ImportOrPlace, "", "logo.svg", Unsupported("works without its window")),
    (AniCraft, SaveAs, "", "intro", Unsupported("works without its window")),
    (CADCraft, NewDoc, "", "booth", Does(&["new"], None)),
    (CADCraft, Open, "", "booth.dxf", Does(&["open"], None)),
    (CADCraft, Export, "pdf", "booth", Does(&["exportpdf"], Some("booth.pdf"))),
    (CADCraft, Export, "svg", "booth", Does(&["export"], Some("booth.svg"))),
    (CADCraft, Export, "jpeg", "booth", Unsupported("does not export the format \"jpeg\"")),
    (CADCraft, ImportOrPlace, "", "plan.dwg", Does(&["import"], None)),
    (CADCraft, ImportOrPlace, "", "photo.jpg", Does(&["imageattach"], None)),
    (CADCraft, SaveAs, "", "booth", Does(&["saveas"], Some("booth.dxf"))),
    (SolidCraft, NewDoc, "", "bottle", Does(&["file.new"], None)),
    (SolidCraft, Open, "", "bottle.step", Does(&["doc.open"], None)),
    (SolidCraft, Export, "stl", "bottle", Does(&["file.export"], Some("bottle.stl"))),
    (SolidCraft, Export, "pdf", "bottle", Unsupported("does not export the format \"pdf\"")),
    (SolidCraft, ImportOrPlace, "", "cap.step", Does(&["file.insert_step"], None)),
    (SolidCraft, ImportOrPlace, "", "label.svg", Does(&["sketch.insert_svg"], None)),
    (SolidCraft, ImportOrPlace, "", "photo.png", Unsupported("inserts STEP/IGES")),
    (SolidCraft, SaveAs, "", "bottle", Does(&["file.save_as"], Some("bottle.sc"))),
    (TextureCraft, NewDoc, "", "bottle", Does(&["project.new"], None)),
    (TextureCraft, Open, "", "bottle.tcraft", Does(&["file.open"], None)),
    (TextureCraft, Export, "glb", "bottle", Does(&["file.exportMesh"], Some("bottle.glb"))),
    (TextureCraft, Export, "png", "bottle", Does(&["file.exportTextures"], None)),
    (TextureCraft, Export, "pdf", "bottle", Unsupported("does not export the format \"pdf\"")),
    (TextureCraft, ImportOrPlace, "", "label.png", Does(&["resource.import"], None)),
    (TextureCraft, SaveAs, "", "bottle", Does(&["file.saveAs"], Some("bottle.tcraft"))),
    (MaterialCraft, NewDoc, "", "brushed-steel", Does(&["file.newPackage", "file.new"], None)),
    (MaterialCraft, Open, "", "brushed-steel.sbs", Does(&["file.open"], None)),
    (MaterialCraft, Export, "png", "brushed-steel", Does(&["file.export"], None)),
    (MaterialCraft, Export, "mcmat", "brushed-steel", Does(&["file.exportMaterial"], Some("brushed-steel.mcmat"))),
    (MaterialCraft, Export, "svg", "brushed-steel", Unsupported("does not export the format \"svg\"")),
    (MaterialCraft, ImportOrPlace, "", "scratches.png", Does(&["file.importBitmap"], None)),
    (MaterialCraft, SaveAs, "", "brushed-steel", Does(&["file.saveAs"], Some("brushed-steel.sbs"))),
];

/// The requests the fake ran: engine commands by id, methods by name (not the reads, nor the
/// commands that ask how a job or a render is doing).
fn ran(fake: &craftcrew_testkit::FakeCraft) -> Vec<String> {
    fake.requests()
        .unwrap()
        .iter()
        .filter_map(|r| match r["method"].as_str()? {
            "engine.execute" => r["params"]["command"].as_str().filter(|c| !matches!(*c, "jobs.list" | "renderQueue.list")).map(str::to_owned),
            // The `command.run` channel (TextureCraft, MaterialCraft).
            "command.run" => r["params"]["id"].as_str().map(str::to_owned),
            m @ ("app.open" | "app.save" | "app.export") => Some(m.to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_app_every_action() {
    for app in CraftApp::ALL.iter().copied() {
        let fake = FakeCraftConfig::new(app).spawn().unwrap();
        let mut client = ControlClient::new(app, fake.port(), fake.token().map(str::to_owned));
        // What the installed version has, asked at work.
        let raw = capabilities::fetch(&mut client).unwrap();
        let commands: BTreeSet<String> = capabilities::parse(app, &raw).into_iter().map(|c| c.id).collect();
        let dir = tempfile::tempdir().unwrap();
        let rows: Vec<_> = TABLE.iter().filter(|r| r.0 == app).collect();
        assert_eq!(rows.iter().map(|r| r.1).collect::<BTreeSet<_>>().len(), 5, "{app}: every action has a row");
        for (_, op, format, name, expect) in rows {
            let path = dir.path().join(name);
            let plan = check(app, adapter(app).plan(*op, &path, format), &commands);
            let row = format!("{app} {op:?} {format}");
            match expect {
                Unsupported(why) => match &plan {
                    Plan::Unsupported(text) => assert!(text.contains(why), "{row}: {text}"),
                    Plan::Calls(_) => panic!("{row}: should be unsupported"),
                },
                Does(requests, file) => {
                    assert!(plan.is_supported(), "{row}: {plan:?}");
                    let before = ran(&fake).len();
                    let replies = run(&mut client, &plan).unwrap_or_else(|e| panic!("{row}: {e}"));
                    // One reply per request; the looks at the open documents are not in `ran`.
                    let Plan::Calls(calls) = &plan else { panic!("{row}: {plan:?}") };
                    assert_eq!(replies.len(), calls.len(), "{row}");
                    assert_eq!(ran(&fake)[before..], requests.iter().map(|r| (*r).to_owned()).collect::<Vec<_>>()[..], "{row}");
                    if let Some(file) = file {
                        assert!(dir.path().join(file).is_file(), "{row}: {file} not written");
                    }
                }
            }
        }
        // Unsupported actions are said, never run.
        let e = run(&mut client, &Plan::Unsupported("none".into())).unwrap_err();
        assert_eq!(e.to_string(), "not supported: none");
    }
}

/// Placing into PhotoCraft, whose automation refuses the Place commands: the file is opened as a
/// document of its own, its layers copied into the document that was active, and it is closed
/// again; each request names its document by the index read from `ui.inspect`.
#[test]
fn placing_into_photocraft_opens_copies_and_closes() {
    use craftcrew_craft::adapters::{Call, Doc, Docs};
    let fake = FakeCraftConfig::new(PhotoCraft).spawn().unwrap();
    let mut client = ControlClient::new(PhotoCraft, fake.port(), fake.token().map(str::to_owned));
    let commands: BTreeSet<String> = capabilities::parse(PhotoCraft, &capabilities::fetch(&mut client).unwrap()).into_iter().map(|c| c.id).collect();
    let session = |client: &mut ControlClient| client.call("ui.inspect", json!({})).unwrap()["session"].clone();
    // Two documents, the first one active: the one opened lands after both.
    client.call("engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    client.call("engine.execute", json!({"command": "document.activate", "params": {"document": 0}})).unwrap();
    assert_eq!((session(&mut client)["active"].clone(), session(&mut client)["documents"].as_array().unwrap().len()), (json!(0), 2));

    let plan = check(PhotoCraft, adapter(PhotoCraft).import_or_place(Path::new("/x/exchange/logo-1.png")), &commands);
    let replies = run(&mut client, &plan).unwrap();
    assert_eq!(replies.len(), 6);
    let sent: Vec<(String, Value)> = fake
        .requests()
        .unwrap()
        .iter()
        .filter(|r| r["method"] == "engine.execute")
        .map(|r| (r["params"]["command"].as_str().unwrap().to_owned(), r["params"]["params"].clone()))
        .collect();
    assert_eq!(
        sent[2..],
        [
            ("layer.copyToDocument".to_owned(), json!({"document": 0, "source": 2, "center": true})),
            ("document.activate".to_owned(), json!({"document": 0})),
            ("file.close".to_owned(), json!({"document": 2, "save": "discard"})),
        ]
    );
    let after = session(&mut client);
    assert_eq!(after["active"], 0, "{after}");
    let names: Vec<&str> = after["documents"].as_array().unwrap().iter().map(|d| d["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Untitled", "Untitled-2"], "the opened file is closed again");
    assert_eq!(after["documents"][0]["layers"], json!(["Background", "Background of logo-1.png"]));

    // A version without `document.activate` goes without it; one without the copy cannot place.
    let without: BTreeSet<String> = commands.iter().filter(|id| *id != "document.activate").cloned().collect();
    let Plan::Calls(calls) = check(PhotoCraft, adapter(PhotoCraft).import_or_place(Path::new("/x/a.png")), &without) else { panic!() };
    assert_eq!(calls.iter().filter_map(Call::command_id).collect::<Vec<_>>(), ["layer.copyToDocument", "file.close"]);
    let old: BTreeSet<String> = commands.iter().filter(|id| *id != "layer.copyToDocument").cloned().collect();
    assert_eq!(
        check(PhotoCraft, adapter(PhotoCraft).import_or_place(Path::new("/x/a.png")), &old),
        Plan::Unsupported("PhotoCraft has no command `layer.copyToDocument` in this version".into())
    );

    // What is read on the way. No document: nothing to place into.
    let mut docs = Docs::default();
    let none = docs.keep(PhotoCraft, Doc::Target, None, &json!({"session": {"active": 0, "documents": []}})).unwrap_err();
    assert_eq!(none, "PhotoCraft has no open document to place into: open or make one first");
    assert!(docs.fill(&json!({"document": Doc::Target.param()})).unwrap_err().contains("not known yet"));
    // A tab that opened before the target moves the target up.
    let two = json!({"session": {"active": 1, "documents": [{"name": "a.psd"}, {"name": "b.psd"}]}});
    docs.keep(PhotoCraft, Doc::Target, None, &two).unwrap();
    let front = json!({"session": {"active": 0, "documents": [{"name": "logo.png"}, {"name": "a.psd"}, {"name": "b.psd"}]}});
    docs.keep(PhotoCraft, Doc::Opened, Some("/x/logo.png"), &front).unwrap();
    assert_eq!((docs.index(Doc::Target), docs.index(Doc::Opened)), (Some(2), Some(0)));
    assert_eq!(
        docs.fill(&json!({"document": Doc::Target.param(), "source": Doc::Opened.param(), "at": [1, 2]})).unwrap(),
        json!({"document": 2, "source": 0, "at": [1, 2]})
    );
    // The file did not open as a document of its own, or the user switched documents meanwhile:
    // nothing is copied and nothing closed.
    let mut docs = Docs::default();
    docs.keep(PhotoCraft, Doc::Target, None, &two).unwrap();
    assert!(
        docs.keep(PhotoCraft, Doc::Opened, Some("/x/logo.png"), &two)
            .unwrap_err()
            .contains("did not open /x/logo.png as a document of its own (2 open before, 2 after)")
    );
    let switched = json!({"session": {"active": 0, "documents": [{"name": "a.psd"}, {"name": "b.psd"}, {"name": "logo.png"}]}});
    let e = docs.keep(PhotoCraft, Doc::Opened, Some("/x/logo.png"), &switched).unwrap_err();
    assert!(
        e.contains("the active document of PhotoCraft is \"a.psd\", not /x/logo.png") && e.contains("Nothing was copied and nothing closed"),
        "{e}"
    );
    assert_eq!(docs.index(Doc::Opened), None);
}

#[test]
fn a_version_without_a_command_marks_that_action_unsupported() {
    // The support table of an app follows its `engine.commands`: drop the export command and
    // only export goes.
    let app = VectorCraft;
    let fixture: Vec<Value> = craftcrew_testkit::fixture_commands(app);
    let all: BTreeSet<String> = capabilities::parse(app, &Value::Array(fixture)).into_iter().map(|c| c.id).collect();
    let without: BTreeSet<String> = all.iter().filter(|id| *id != "document.export").cloned().collect();
    let full = support(app, &all);
    let less = support(app, &without);
    assert!(full.iter().all(|(_, _, plan)| plan.is_supported()), "{full:?}");
    for (op, format, plan) in less {
        assert_eq!(plan.is_supported(), op != Export, "{op:?} {format:?}");
    }
    // A method an app does not have is the same.
    assert!(
        !check(FilmCraft, Plan::Calls(vec![craftcrew_craft::adapters::Call::Method { name: "app.open", params: Value::Null }]), &all).is_supported()
    );
}
