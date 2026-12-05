# Experimental Unicode text

The client can opt into Arabic shaping, bidirectional layout, font fallback and
color emoji with `--experimental-unicode`. This is a deliberate extension to the
5065 presentation, preparing the UI for a future UTF-8 server. Online remains the
default; the text flag does not select offline mode or change network encoding.
No text engine or font download runs automatically in the default legacy mode.

## Run and prepare fonts

```powershell
./scripts/windows/unicode-fonts.ps1
./scripts/windows/run.ps1 -ExperimentalUnicode -Offline
# Or use the same rendering with the current online server:
./scripts/windows/run.ps1 -ExperimentalUnicode
```

```sh
bash scripts/linux/unicode-fonts.sh
bash scripts/linux/run.sh --experimental-unicode --offline
bash scripts/linux/run.sh --experimental-unicode
```

The font helper explicitly downloads Noto Color Emoji **v2.051** and its SIL Open
Font License into ignored `assets/fonts/`, outside the frozen 5065 installation.
Both files are pinned by SHA-256 in `tools/fonts/manifest.tsv`; differing existing
files are preserved and rejected. The runtime also verifies the font hash before
loading it. Startup makes no network requests. Without the local font, the text
engine uses installed emoji fonts, whose sequence/flag coverage varies; Windows'
system font rendered the Egyptian flag as letters in the first comparison.
The prepared Noto font renders it as a flag. Arabic letters use installed
Arabic-capable fonts through fallback. Font coverage is finite, not a guarantee
for every Unicode character or every future emoji release.

## Presentation and editing

`unicode_text.rs` shares cosmic-text 0.19 shaping/bidi/line breaking and Swash
rasterization across frontend textboxes, messages, descriptions, NPC pages and
inputs, tooltips, names and chat display. Arabic text is stored in logical UTF-8
order; it is never manually reversed. Numeric and English runs retain bidi layout.
RTL field and dialog/tooltip text areas right-align within their existing bounds;
the original artwork and whole interface are not mirrored or translated.

Frontend input uses extended grapheme boundaries for deletion and movement, so
Arabic combining marks, skin tones, flags and joined family emoji remain intact.
Non-password fields use shaped visual caret positions and left/right movement;
passwords remain masked and are not passed to the shaping/raster cache. Existing
committed keyboard/IME text input remains available. This does not add an emoji
picker, clipboard/range-selection editor or a new chat composer/send protocol.

Field insertion remains bounded (15 graphemes and at most 1024 UTF-8 bytes for
frontend fields). Experimental NPC fields accept bounded Unicode locally; native
byte limits are revalidated on submission. Wrapping uses shaped cluster advances,
including emoji, rather than summing individual character widths. ASCII retains
the existing renderer. Non-ASCII rasters are cached with 128-entry/16-MiB limits;
fallback fonts are scanned once at opt-in startup, and glyph rasters are reused.

## Legacy server boundary and future UTF-8

UI/domain strings are Rust UTF-8 `String`s. The current compatibility transport
continues strict GBK/CP936 decoding and encoding, including its original packet
sizes, byte-length strings and credential/name limits. Unsupported Arabic/emoji
submission is rejected rather than replaced with `?`, transliterated or emitted
as UTF-8 into a legacy packet. The flag does not alter the database or protocol.
Local offline names and synthetic NPC/tooltips can exercise text the server
cannot yet provide. Synthetic examples never become server-owned state.

A future UTF-8 server needs an explicit agreed wire profile, including byte
limits and storage changes. Select its decoder/encoder at that boundary and keep
the same UTF-8 UI paths. Do not guess an encoding from whether bytes happen to
validate as UTF-8. Rendering support does not establish multiplayer chat delivery,
UTF-8 server interoperability or completion of the currently pending chat system.

The native research reused the bounded byte-string layouts documented in
[the packet catalog](protocol-packets.md) and the supplied GBK resources described
in [server English](server-english.md). Additional REA 7.0.0 dossiers under
`private-validation/unicode-research/` inspect frozen client 0x469599 (narrow-char
status formatting/render call) and server 0x427d8e (NPC-context cleanup).
Those functions do not prove an exhaustive audit of original Unicode support.
This extension leaves those native protocol/context semantics intact.

## Checks

```powershell
./scripts/windows/run.ps1 -ExperimentalUnicode -CheckUnicode private-validation/ui-review/new-unicode
./scripts/windows/run.ps1 -ExperimentalUnicode -CheckWorldUi private-validation/protocol/native-equipment-windows-01.json -UiOutput private-validation/ui-review/new-unicode-world
```

```sh
bash scripts/linux/run.sh --experimental-unicode --check-unicode private-validation/ui-review/new-unicode
bash scripts/linux/run.sh --experimental-unicode --check-world-ui private-validation/protocol/native-equipment-windows-01.json private-validation/ui-review/new-unicode-world
```

Use a locally available recorded native snapshot for the world-UI check; it is
not distributed. These checks open no sockets, audio devices or interactive game
window. `--check-unicode` writes `unicode-text.png`, `unicode-text.json`,
`unicode-npc.png`, `unicode-rich.png`, `unicode-notice.png`, `unicode-login.png`
and `unicode-creation.png`, checks missing
glyphs, RTL caret positions, wrapping, cache reuse/bounds and actual textbox
grapheme deletion. The world-UI check adds `unicode-chat-tooltip.png` using a
temporary local metadata/name/message fixture that is restored afterward.
The font and all generated images stay outside public source packaging.

December 5 verification: 251 workspace tests and Clippy passed, as did MSVC
checking and GNU Windows/Linux builds. The Windows headless checks passed with
zero missing glyphs in the samples, RTL caret/wrap/cache checks, frontend and NPC
exports, plus actual world-UI chat/tooltip composition. The exported Arabic,
mixed-color bidi label, emoji, login, creation and NPC images were inspected.
No live player or server data changed. Linux GUI/font behavior and interactive
typing remain separate checks; this does not claim UTF-8 server interoperability.
