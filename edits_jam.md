# edits_jam.md — Contesto delle modifiche del branch `feat/jam-jg-compat`

Branch: `feat/jam-jg-compat` (base `2345281b`). Obiettivo: rendere la mod **Just Assorted Mods (JAM)**
pienamente compatibile con nv-rs, implementando in `crates/johnnyguitar` i comandi JohnnyGuitar NVSE
5.28 che JAM usa e che mancavano. Nessuna modifica a JAM o ai suoi script; `slots.rs`/`table.rs`
non toccati (gli slot c'erano già).

## Comandi implementati (tutti testati, `cargo test -p johnnyguitar` → 105 verdi)

| # | Opcode | Comando | Commit | Note |
|---|--------|---------|--------|------|
| 1 | `0x3103` | `GetBaseEffectAV` | `75214e29` | `fn_form.rs`; `EffectSetting` archtype/actorVal (`+0x98`/`+0x9C`) |
| 2 | `0x3104` | `GetBaseEffectArchetype` | `75214e29` | `fn_form.rs` |
| 3 | `0x3136` | `GetCustomMapMarker` | `57049909` | `fn_ui.rs`; vcall `0x77A400` sul player |
| 4a | `0x319e` | `ToggleDisableSaves` (stato+handler) | `c7e0d27f` | `systems/disabled_saves.rs`; chiave = indice mod a `script+0xC` |
| 4b | `0x319e` | `ToggleDisableSaves` (seam save) | `6f6129d4` | seam `e.site()` alle righe JG `0x007C_BDC7`/`0x0085_0442`/`0x0085_09C7`; `engine-core` + `engine-fallout-misc` + `engine-fallout-interface` |
| 5 | `0x31a5` | `IsCrimeOrEnemy` | `6c27a26a` | `fn_gameplay.rs`; offset confermati dalla disassembla del DLL 5.28 |
| 6 | `0x3199` | `SendStealingAlarm` | `7eb0d1f2` | `fn_gameplay.rs`; walk `ExtraContainerChanges`/`ExtraOwnership` |
| 7 | `0x3109` | `TogglePipBoy` | `d4307e98` | `fn_gameplay.rs`; thiscall `0x70F4E0`/`0x70F690` su `InterfaceManager` |
| 8 | `0x310a` | `GetCalculatedWeaponDPS` | `a1cf2a6e` | `fn_form.rs`; nessun conflitto con la fix JIP O18 (JG passa `use_perks=1`) |
| 9-10 | `0x317a`/`0x317b` | `HighlightBodyPartAlt`/`DeactivateAllHighlightsAlt` | `ad77873c` | forward alla funzione script di gioco `0x5BB570`/`0x5BB6C0` |
| E1 | `0x3174` | `GetActorValueAlt` (extra, non usato da JAM) | `ff31a647` | `fn_av.rs` (nuovo); forward a `0x5BD8A0` |

## Cosa toccare in gioco (checklist per il tester)

- Avviare con JohnnyGuitar "installato" (`NV_JG_INSTALLED` / risposta di JG) e caricare un save con JAM attivo.
- **JVO**: marker mappa personalizzato (`GetCustomMapMarker`), `IsCrimeOrEnemy`.
- **JWH/HUD**: `GetCalculatedWeaponDPS` (DPS arma calcolata con perk/munizioni), `TogglePipBoy`/`TogglePipBoyLight`, `GetBaseEffectAV`/`GetBaseEffectArchetype`.
- **JLM**: `SendStealingAlarm` (allarme furto container).
- **JBT**: `HighlightBodyPartAlt`/`DeactivateAllHighlightsAlt`, `ToggleDisableSaves` (blocco save per mod: NORMAL/AUTO/QUICK/SYSTEM/FORCED — prova un quicksave con un mod che blocca).
- MCM e `ySIGetTagTrait` sono già coperti da nv-rs (nessun lavoro richiesto).

## Stato build/test

- `cargo test -p johnnyguitar`: **105 verdi** (1 ignorato), fmt e clippy puliti.
- Crate toccati dal seam 4b: engine-core 1259, johnnyguitar 82→(ora 105), interface 3056, misc 1458 verdi (al momento del commit 6f6129d4).
- `cargo check --workspace` fallisce su `alsa-sys`/`ds-mix` (libasound non installato): preesistente,
  non legato a queste modifiche; verifica a livello crate.

## Riferimenti

- Sorgenti JG 5.28 (repo `carxt/JohnnyGuitarNVSE`, tag `5.28`, commit `0eaeb5f`) riportati verbatim
  in `JAM.md` §7 (appendice) del documento di lavoro.
- Confronto con la PR draft `slaterain/nv-rs#911`: il branch è allineato all'architettura attuale
  (`slots.rs`/`commands/fn_*.rs`) e più avanti su `GetCustomMapMarker` e `ToggleDisableSaves`.