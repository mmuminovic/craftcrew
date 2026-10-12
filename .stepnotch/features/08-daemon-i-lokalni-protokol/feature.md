---
schema_version: 1
id: eacb7732-e5d8-4ef2-99a8-7142a7c02dfd
slug: daemon-i-lokalni-protokol
title: Daemon i lokalni protokol
order: 8
status: pending
plan: 02-faza-2-desktop-aplikacija-egui
---

## Daemon i lokalni protokol

`ork daemon` drži jedan TaskRunner u pozadini, pa zadaci rade i kad se prozor zatvori. CLI, desktop aplikacija i (u Fazi 3) `ork mcp` su klijenti preko Unix socket-a `~/.orkestar/ork.sock` (prava 0600) sa JSON linijama. Nema HTTP-a ni tokena. Sve i dalje radi samo preko pretplata.
