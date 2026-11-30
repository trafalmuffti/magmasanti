# Fonts

All fonts are open source under the SIL Open Font License 1.1 (OFL).

| File | Family | Use | Source |
|---|---|---|---|
| Oswald-Bold.ttf | Oswald Bold (700) | Headers, titles, wordmark | Google Fonts — https://fonts.google.com/specimen/Oswald |
| ArchivoNarrow-Bold.ttf | Archivo Narrow Bold (700) | Body / UI text | Google Fonts — https://fonts.google.com/specimen/Archivo+Narrow |
| Mono.ttf | Courier Prime Bold (700) | Editable text, terminal (Courier New equivalent) | Google Fonts — https://fonts.google.com/specimen/Courier+Prime |

Downloaded as static TTFs via the Google Fonts css2 API (fonts.gstatic.com).
Re-download with `scripts/fetch-fonts.sh`.

Fallback at runtime: if a file in `assets/fonts/` is missing, Magmasanti tries
`/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf` and
`/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf`, then panics with a clear message.
