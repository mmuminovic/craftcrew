# Orkestar

Orkestar je lokalni program u Rustu iz kog upravljaš zvaničnim ArtCraft aplikacijama
(VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft) instaliranim iz
DMG-a. Napišeš prompt, a Claude Code i Codex, preko tvoje mesečne pretplate (nikad API),
rade direktno u aplikacijama kroz njihov kontrolni kanal i MCP: pokreću komande, prave
snimke ekrana, prebacuju fajlove iz jedne aplikacije u drugu i izvršavaju recepte kroz više
aplikacija. Kod ArtCraft aplikacija se nikad ne menja. Interfejsi su desktop aplikacija
`orkestar`, CLI `ork` i pozadinski proces `ork daemon`; arhitektura i tvrda pravila su u
[`docs/ARHITEKTURA.md`](docs/ARHITEKTURA.md).

## Razvoj

```sh
cargo xtask ci                 # fmt --check, clippy -D warnings, testovi, provera slojeva
cargo xtask layers             # samo provera slojeva (ko sme da zavisi od egui/eframe)
cargo run -p ork -- --help     # CLI iz radnog stabla
cargo install --path apps/ork  # globalni `ork` u ~/.cargo/bin
```

`cargo xtask ci` mora da prođe pre nego što je posao gotov. Testovi ne troše pretplatu i ne
diraju prave aplikacije (vidi `AGENTS.md`).
