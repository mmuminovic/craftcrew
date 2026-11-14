---
schema_version: 1
id: 8cc5d94b-523f-4330-9e00-42f9537f9d5a
slug: rad-po-fazama-plan-first
title: Rad po fazama (Plan first)
order: 38
status: in_progress
plan: 14-rad-po-fazama-plan-first
---

Sesija može raditi veliki zahtjev po fazama: agent prvo napravi plan (`plan.md`) bez rada u aplikacijama, korisnik ga odobri, ispravi ili odbaci, pa se faze izvršavaju jedna po jedna — svaka staje s izvještajem (urađeno, NIJE urađeno, fajlovi, vizuelni pregled) i čeka Approve / Improve / Decline. Auto-accept i Auto-next omogućavaju da CraftCrew sve odradi do kraja bez zaustavljanja, a korisnik kasnije pregleda svaku fazu i i dalje je može popraviti ili odbaciti (što ponovo pokreće nju i faze koje od nje zavise). Odobrene faze su zaključane. Radi u obje vrste sesija (jedan agent i agent po aplikaciji), iz aplikacije, CLI-ja i MCP-a.
