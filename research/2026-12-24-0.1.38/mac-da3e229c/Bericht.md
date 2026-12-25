# Mac-Nachlauf für dev-0.1.38

Geprüft wurde der private, abgetrennte Checkout von da3e229c3098c5ea1a22dae0de513edd2ba29c3a. Basis des Deltas war 767f14c5021ba812d5f8d3d336583c885f2308d4. Die Repository-Toolchain nightly-2026-11-14 lief nativ auf aarch64-apple-darwin, macOS 27.3.

## F21 und die sieben bisherigen Mischprofile

Die sechs ausführbaren Profile ergaben 42 von 42 Übereinstimmungen. Die Tabelle gibt die native Ausgabe für jeden Aufruf wieder. Bei einem Zahlenwert antwortete der Server mit HTTP 200 und diesem Wert. Bei panic antwortete er mit HTTP 500 wegen Überlauf.

| Profil | Cargo-Ausgabe in Aufrufreihenfolge beziehungsweise HTTP-Antwort |
|---|---|
| crate-off | `0 44`, `1 44`, `2 44`, `3 panic`, `4 panic`, `5 3`, `6 panic` |
| library-never-on | `0 44`, `1 44`, `2 44`, `3 panic`, `4 panic`, `5 3`, `6 44` |
| strings-strsim-off | `0 panic`, `1 panic`, `2 panic`, `3 panic`, `4 panic`, `5 3`, `6 panic` |
| profile-off-flag-on | `0 panic`, `1 panic`, `2 panic`, `3 panic`, `4 panic`, `5 3`, `6 panic` |
| page-off-profile-on-flag-off | `0 44`, `1 44`, `2 44`, `3 44`, `4 44`, `5 3`, `6 44` |
| cfg-named-like-the-flag | `0 44`, `1 44`, `2 44`, `3 panic`, `4 panic`, `5 3`, `6 panic` |
| debug-assertions-flag | HTTP 501, `set debug-assertions` |
| other-opt-level | HTTP 501, `another opt-level than a crate beside it` |

## F19 und F20

Der neue Repositorytest für F19 beantwortete alle vier Manifestzustände im Serverprozess 29676. Die Profile wechselten A → B → A → B. A schaltet die Überlaufprüfung für m aus. B schaltet sie für l aus und für m ein. Cargo lieferte der Reihe nach `1 1 44`, `panic`, `1 1 44`, `panic`. HTTP lieferte zweimal 200 mit `1 1 44` und dazwischen sowie am Ende 500 wegen Überlauf. Der exakte F19-Prüferfall steht aus.

Im kombinierten F20-Test über die gemeinsam verwendete Instanz und die Vtable antwortete der Server mit HTTP 501. Die Begründung lautet `two libraries share an instance of a generic function with other overflow checks, and which of them the page would take is not followed yet`. Der isolierte Prüferfall bleibt offen. Der bestehende Registry-Wechseltest durchlief zusätzlich sechs Manifestzustände und erreichte dort 42/42 Vergleiche.

## Defensive Suite

502 eindeutige Fälle. 339 vollständig bestanden, 14 teilweise bestanden, 114 ausgelassen, 34 ignoriert, 1 fehlgeschlagen. Die 130 wirksamen Skipzeilen sind einzeln archiviert. T1 und Include-Linktausch wurden ausgelassen.

documents_and_installer_stay_in_step

```text
tests/acceptance.rs:10861:13:
assertion `left == right` failed: docs/de/CHANGELOG.md: headings differ from CHANGELOG.md
  left: [1, 41, 455]
 right: [1, 42, 462]
```

## Port- und Rohbelege

Die Festportprobe erfasste Elternprozess 7241 auf 21138 und Serverkind 7243 auf 21139. Die native Cargo-Probe gab `probe through` und Exitcode 17 zurück. Alle 962 erfolgreichen protokollierten Bindungen lagen in 21120–21139. 2 Bindungsversuche wurden abgewiesen. Die Abschlussprobe konnte jeden der 20 Ports auf IPv4 und IPv6 binden und abhören. Git meldete nach der Suite einen sauberen Checkout. Es wurde kein Commit erstellt.

Vergleich.jsonl enthält Profil, Aufruf, nativen Text, HTTP-Status, Antworttext und Server-PID. Bei einer vorgesehenen Ablehnung ruft der Originaltest Cargo für diese Lage nicht auf. Benutzer- und temporäre Pfade sind in den archivierten Antworten ersetzt. Dieser Lauf gehört zum Entwicklungsstand 0.1.38.
