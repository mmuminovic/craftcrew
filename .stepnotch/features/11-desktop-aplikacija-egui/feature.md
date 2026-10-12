---
schema_version: 1
id: 028494ed-3f64-4f17-a59b-0172aefd42c5
slug: desktop-aplikacija-egui
title: Desktop aplikacija (egui)
order: 11
status: in_progress
plan: 03-faza-3-desktop-aplikacija-egui
---

## Desktop aplikacija (egui)

Nativna aplikacija `orkestar` (eframe/egui 0.36 + `craft-ui`, kao Craft aplikacije), po skici https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB. UI je tanak: `orkestar-ui-egui` zavisi samo od `orkestar-proto` i `orkestar-ipc` i sve radi preko daemon-a. Tekstovi na srpskom. Za UI rad agent gleda rezultat preko kontrolnog kanala Orkestra (`--control 7990`, `ui.screenshot`) i piše `egui_kittest` testove.
