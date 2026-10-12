---
schema_version: 1
id: 963e6d43-1a4a-4593-a631-ed4858def1ed
slug: desktop-aplikacija-egui
title: Desktop aplikacija (egui)
order: 9
status: pending
plan: 02-faza-2-desktop-aplikacija-egui
---

## Desktop aplikacija (egui)

Nativna aplikacija `orkestar` (eframe/egui 0.36 + `craft-ui`, kao ostale Craft aplikacije). UI je tanak: `orkestar-ui-egui` zavisi samo od `orkestar-proto` i `orkestar-ipc` i sve radi preko daemona. Tekstovi na srpskom. Za UI rad agent gleda rezultat preko kontrolnog kanala (`--control 7990`, `ui.screenshot`) i piše `egui_kittest` testove.
