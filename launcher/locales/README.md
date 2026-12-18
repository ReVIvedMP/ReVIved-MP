# Language packs

The launcher's window is drawn in English in the code, and every line goes through `t()` in
[`../src/i18n.rs`](../src/i18n.rs). A language pack is one JSON file mapping those English lines to
another language. English is what a missing line falls back to, so a pack never has to be complete.

Built in: [`en.json`](en.json) (English, the originals) and [`zh-Hans.json`](zh-Hans.json)
(Simplified Chinese). Settings > Language lists them plus "Auto", which uses the language Windows is
in.

## Add a language

1. Copy `en.json` to `<code>.json`, e.g. `de.json` or `pt-BR.json`.
2. Fill in the metadata and translate as many lines as you like:

   ```json
   {
     "language": "de",
     "name": "Deutsch",
     "texts": {
       "Servers": "Server",
       "Settings": "Einstellungen"
     }
   }
   ```

3. Drop the file in `locales\` beside `ReVIved-Launcher.exe`, or in `%APPDATA%\ReVIved\locales\`
   (that copy wins). Restart the launcher and pick it in Settings > Language. No rebuild needed.

To ship a language with the launcher instead, put the file here and add one line to `BUILTIN` in
`src/i18n.rs`.

## Keys

A key is the English line exactly as it appears in the window, spaces included. Lines built at
runtime have `{name}` holes: keep the holes but put them where your language needs them:

```json
"Installed ReVIved {version}.": "ReVIved {version} installiert."
```

`en.json` needs no `texts`: English is the fallback. Lines still assembled in English with
`format!` show up untranslated; wrapping that call site in `i18n::t_args` makes it translatable.

## Codes

Use a BCP 47 code (`de`, `pt`, `pt-BR`, `zh-Hans`, `zh-Hant`). A requested code that has no pack
falls back to the language without the country (`pt-BR` → `pt`), then for Chinese to the other
script, then to English.
