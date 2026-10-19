---
schema_version: 1
id: b2fc74c8-4cfb-4d67-ad9d-e17fc9221166
slug: craftcrew-na-windowsu
title: CraftCrew na Windowsu
order: 26
status: in_progress
plan: 11-linux-i-windows
---

Da bi CraftCrew radio na Windowsu, sam mora da se kompajlira i radi tamo. Danas zavisi od Unixa: IPC je preko Unix soketa, a koriste se i `rustix`, `PermissionsExt`, `process_group` i `ps`. Ova celina odvaja te delove po platformi, dodaje Windows transport za IPC, listu procesa i čisto gašenje preko WM_CLOSE. Na ovom Macu se proverava sa `cargo check --target`, a prava provera traži Windows mašinu.
