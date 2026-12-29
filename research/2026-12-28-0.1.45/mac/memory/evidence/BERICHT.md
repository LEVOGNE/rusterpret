# Rusterpret v0.1.44 · macOS-Speicherlauf für 0.1.45

**Befund offen.** In beiden abgeschlossenen Serien überschritten je zwei Worker die 3-MiB-Spanne ab 20.000 Vorbereitungen. Es gab keine anhaltende Stufe nach der unten dokumentierten Regel und keinen Anstieg über 5 MiB zwischen zwei Messpunkten in diesem Abschnitt.

Mac17,6 (Apple M5 Max, 18 logische CPUs, 64 GiB RAM), macOS 27.3 (26C62), arm64. Frei vor dem Lauf 582.4 GiB.

cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked in privates Verzeichnis. Tag-Commit und Paket-VCS stimmen überein. Binary-SHA-256 `555101b52c98d998e24b74f887877ab8e63e3fec0116d70affcfb87ab6e8bb99`.

Vier getrennte Clients bearbeiteten jeweils eine Kopie der 196-zeiligen Vorlage. Jeder schrieb pro Runde eine Zahl im Kommentar fort, rief seine Seite mit x=7 auf und las die Antwort vollständig. Die Auswertung ordnet HTTP 200 mit fresh und steigender Versionsnummer einem erfolgreich vorbereiteten Seitenstand im Serverjournal zu. Stichproben nach je 4.000 Runden folgen measure.py long/lasting. RSS stammt aus ps. Footprint stammt aus dem Feld phys_footprint in Bytes, mit vmmap als Ersatzquelle. Jede Vierersumme enthält ausschließlich Worker. Der Server steht separat. Footprint und RSS sind macOS-Messgrößen. Eine Gleichsetzung mit dem anonymen Speicher unter Linux ist unzulässig.

Für eine Stufe zwischen zwei Punkten gilt ein Abstand von mindestens 1 MiB zwischen zwei zusammenhängenden Messpunkten auf jeder Seite, wenn deren jeweilige Spanne höchstens 0,25 MiB beträgt. Ein isolierter Sprung über 3 MiB ohne bestätigte Stufe führt bei ansonsten unklarem Verlauf zu offen. Der frühe Start von bis zu vier Worker-PIDs ist als regulärer Aufbau erfasst. Ein Starterprobelauf wurde beendet, bevor die Messserie mit frischem Cache begann.

CPU-Auslastung des gesamten Macs inkl. Messlauf über 10-s-Intervalle (min/Median/max) 13.4/19.1/56.3 %. 227 Intervalle. Die Restlast wurde aus aggregierten Daten berechnet.

## series-1 · offen

100,000 bestätigte Vorbereitungen bei 100,000 Anfragen. 1237.3 s, 80.82 Vorbereitungen/s. Kaltstart 18.36 s. 0 HTTP-Antworten mit anderem Status als 200, 0 Transportfehler.

Pro Seite bestätigte Vorbereitungen [25000, 25000, 25000, 25000], letzte Versionen [25000, 25000, 25000, 25000]. Journalabgleich {'server_ready': 100000, 'client_verified': 100000, 'server_only': 0, 'client_only': 0, 'server_duplicates': 0, 'client_duplicates': 0}.

Lastmittel über 1 min (min/Median/max) 2.51/4.31/7.35. 0 Stichprobenfehler bei der Prozessbeobachtung. Im Mittel 18.8 % CPU am gesamten Mac, davon ungefähr 10.3 Prozentpunkte im Server und den vier Workern. Übrige Last rund 8.5 Prozentpunkte, einschließlich Messclients. Auf 18 logische CPUs normiert. Das Hostprotokoll enthält aggregierte CPU-Ticks in 10-s-Abständen, das Serverprotokoll die Arbeiterdiagnosen.

Worker bei Dienstbereitschaft [6826], am ersten 4.000er-Punkt [6826, 6835, 6836, 6837], am Ende [6826, 6835, 6836, 6837]. Beobachtete Identitäten mit erster/letzter Sichtung in Sekunden und Startzeit {'6826': [0.052744, 1237.304292, 'Mon Dec 28 02:30:35 2026'], '6835': [5.105647, 1237.304292, 'Mon Dec 28 02:30:35 2026'], '6836': [5.105647, 1237.304292, 'Mon Dec 28 02:30:35 2026'], '6837': [5.105647, 1237.304292, 'Mon Dec 28 02:30:35 2026']}.

Port 22061 nach dem Ende ohne Listener, übrige PIDs der Servergruppe []. Serverexit -15 nach geplantem Stopp.

Leseregel angewendet auf footprint.
- PID 6826, ab 20.000 Vorbereitungen 29.641 bis 31.782 MiB, Spanne 2.141 MiB, Ende minus Anfang +0.391 MiB.
  - Maximum 31.782 MiB bei 72,000 (887.7 s), grösster Anstieg zwischen zwei Messpunkten 2.141 MiB.
- PID 6835, ab 20.000 Vorbereitungen 25.032 bis 27.798 MiB, Spanne 2.766 MiB, Ende minus Anfang -0.672 MiB.
  - Maximum 27.798 MiB bei 84,000 (1037.5 s), grösster Anstieg zwischen zwei Messpunkten 2.672 MiB.
- PID 6836, ab 20.000 Vorbereitungen 25.251 bis 30.094 MiB, Spanne 4.844 MiB, Ende minus Anfang -0.422 MiB.
  - Maximum 30.094 MiB bei 64,000 (788.7 s), grösster Anstieg zwischen zwei Messpunkten 4.750 MiB.
- PID 6837, ab 20.000 Vorbereitungen 24.782 bis 28.548 MiB, Spanne 3.766 MiB, Ende minus Anfang -1.969 MiB.
  - Maximum 28.548 MiB bei 60,000 (738.0 s), grösster Anstieg zwischen zwei Messpunkten 3.766 MiB.

| Vorbereitungen | Sekunden | Worker-RSS nach PID (MiB) | Worker-RSS Σ | Server-RSS | Worker-Footprint nach PID (MiB) | Worker-Footprint Σ | Server-Footprint |
| ---: | ---: | --- | ---: | ---: | --- | ---: | ---: |
| 0 | 0.06 | 6826=95.984 | — | 28.266 | 6826=33.516 | — | 7.501 |
| 4,000 | 49.57 | 6826=112.078 / 6835=104.969 / 6836=105.438 / 6837=106.141 | 428.625 | 49.844 | 6826=35.891 / 6835=36.844 / 6836=35.579 / 6837=42.798 | 151.112 | 26.344 |
| 8,000 | 99.53 | 6826=113.516 / 6835=105.250 / 6836=105.750 / 6837=106.281 | 430.797 | 50.188 | 6826=32.798 / 6835=26.126 / 6836=29.391 / 6837=34.860 | 123.174 | 25.001 |
| 12,000 | 148.98 | 6826=113.516 / 6835=105.969 / 6836=106.016 / 6837=106.344 | 431.844 | 50.234 | 6826=30.516 / 6835=26.344 / 6836=26.110 / 6837=27.610 | 110.581 | 24.454 |
| 16,000 | 198.80 | 6826=113.641 / 6835=106.125 / 6836=106.094 / 6837=106.766 | 432.625 | 50.344 | 6826=30.282 / 6835=25.704 / 6836=25.798 / 6837=27.344 | 109.128 | 24.204 |
| 20,000 | 246.87 | 6826=113.781 / 6835=106.359 / 6836=106.281 / 6837=106.797 | 433.219 | 50.359 | 6826=30.048 / 6835=25.704 / 6836=25.751 / 6837=26.923 | 108.424 | 23.844 |
| 24,000 | 295.81 | 6826=113.797 / 6835=106.359 / 6836=106.281 / 6837=106.875 | 433.312 | 50.625 | 6826=29.907 / 6835=25.329 / 6836=25.407 / 6837=25.329 | 105.971 | 23.922 |
| 28,000 | 345.20 | 6826=114.109 / 6835=106.781 / 6836=106.438 / 6837=106.953 | 434.281 | 50.625 | 6826=30.219 / 6835=25.688 / 6836=25.548 / 6837=25.032 | 106.487 | 23.813 |
| 32,000 | 394.82 | 6826=114.109 / 6835=106.781 / 6836=106.516 / 6837=107.078 | 434.484 | 50.656 | 6826=29.719 / 6835=25.298 / 6836=25.344 / 6837=25.048 | 105.409 | 23.844 |
| 36,000 | 443.87 | 6826=114.109 / 6835=106.797 / 6836=106.531 / 6837=107.172 | 434.609 | 50.688 | 6826=29.688 / 6835=25.173 / 6836=25.360 / 6837=24.813 | 105.034 | 23.876 |
| 40,000 | 493.50 | 6826=114.109 / 6835=107.562 / 6836=106.859 / 6837=107.250 | 435.781 | 50.688 | 6826=29.688 / 6835=25.891 / 6836=25.376 / 6837=24.891 | 105.846 | 23.844 |
| 44,000 | 543.13 | 6826=114.109 / 6835=107.625 / 6836=106.859 / 6837=107.266 | 435.859 | 50.703 | 6826=29.688 / 6835=25.173 / 6836=25.344 / 6837=24.782 | 104.987 | 23.860 |
| 48,000 | 591.89 | 6826=114.109 / 6835=107.812 / 6836=106.875 / 6837=107.328 | 436.125 | 50.703 | 6826=29.688 / 6835=25.126 / 6836=25.360 / 6837=24.844 | 105.018 | 23.860 |
| 52,000 | 640.42 | 6826=114.109 / 6835=107.812 / 6836=108.594 / 6837=107.359 | 437.875 | 50.719 | 6826=29.673 / 6835=25.126 / 6836=27.079 / 6837=24.813 | 106.690 | 23.876 |
| 56,000 | 688.94 | 6826=114.109 / 6835=107.812 / 6836=112.250 / 6837=109.547 | 443.719 | 50.719 | 6826=29.641 / 6835=25.126 / 6836=28.594 / 6837=26.876 | 110.237 | 23.860 |
| 60,000 | 738.01 | 6826=116.188 / 6835=111.016 / 6836=114.359 / 6837=113.719 | 455.281 | 50.719 | 6826=29.641 / 6835=25.219 / 6836=27.360 / 6837=28.548 | 110.768 | 23.860 |
| 64,000 | 788.70 | 6826=119.797 / 6835=117.094 / 6836=122.391 / 6837=115.453 | 474.734 | 50.719 | 6826=30.173 / 6835=26.516 / 6836=30.094 / 6837=26.188 | 112.971 | 23.860 |
| 68,000 | 837.23 | 6826=122.828 / 6835=117.531 / 6836=123.797 / 6837=117.297 | 481.453 | 50.719 | 6826=29.673 / 6835=25.969 / 6836=25.407 / 6837=25.657 | 106.706 | 23.860 |
| 72,000 | 887.66 | 6826=127.172 / 6835=118.344 / 6836=124.594 / 6837=119.219 | 489.328 | 50.719 | 6826=31.782 / 6835=26.782 / 6836=25.938 / 6837=26.751 | 111.253 | 23.860 |
| 76,000 | 937.58 | 6826=127.328 / 6835=118.484 / 6836=124.609 / 6837=119.266 | 489.688 | 50.719 | 6826=29.844 / 6835=25.219 / 6836=25.251 / 6837=24.829 | 105.143 | 23.860 |
| 80,000 | 986.94 | 6826=127.391 / 6835=119.016 / 6836=124.969 / 6837=119.734 | 491.109 | 50.719 | 6826=29.688 / 6835=25.157 / 6836=25.251 / 6837=24.891 | 104.987 | 23.860 |
| 84,000 | 1037.53 | 6826=128.016 / 6835=122.953 / 6836=125.609 / 6837=120.047 | 496.625 | 50.719 | 6826=29.688 / 6835=27.798 / 6836=25.548 / 6837=24.985 | 108.018 | 23.860 |
| 88,000 | 1087.48 | 6826=128.188 / 6835=123.531 / 6836=125.609 / 6837=120.078 | 497.406 | 50.719 | 6826=29.860 / 6835=25.079 / 6836=25.251 / 6837=24.891 | 105.081 | 23.860 |
| 92,000 | 1137.67 | 6826=128.344 / 6835=124.000 / 6836=126.516 / 6837=120.344 | 499.203 | 50.719 | 6826=29.844 / 6835=25.266 / 6836=26.141 / 6837=25.094 | 106.346 | 23.860 |
| 96,000 | 1188.24 | 6826=128.406 / 6835=124.219 / 6836=126.516 / 6837=121.047 | 500.188 | 50.719 | 6826=29.688 / 6835=25.188 / 6836=25.266 / 6837=25.110 | 105.253 | 23.860 |
| 100,000 | 1237.30 | 6826=129.156 / 6835=124.625 / 6836=126.578 / 6837=121.109 | 501.469 | 50.719 | 6826=30.438 / 6835=25.032 / 6836=25.329 / 6837=24.954 | 105.753 | 23.860 |

## series-2 · offen

100,000 bestätigte Vorbereitungen bei 100,000 Anfragen. 1004.6 s, 99.54 Vorbereitungen/s. Kaltstart 17.88 s. 0 HTTP-Antworten mit anderem Status als 200, 0 Transportfehler.

Pro Seite bestätigte Vorbereitungen [25000, 25000, 25000, 25000], letzte Versionen [25000, 25000, 25000, 25000]. Journalabgleich {'server_ready': 100000, 'client_verified': 100000, 'server_only': 0, 'client_only': 0, 'server_duplicates': 0, 'client_duplicates': 0}.

Lastmittel über 1 min (min/Median/max) 2.85/5.29/9.97. 0 Stichprobenfehler bei der Prozessbeobachtung. Im Mittel 21.6 % CPU am gesamten Mac, davon ungefähr 13.1 Prozentpunkte im Server und den vier Workern. Übrige Last rund 8.5 Prozentpunkte, einschließlich Messclients. Auf 18 logische CPUs normiert. Das Hostprotokoll enthält aggregierte CPU-Ticks in 10-s-Abständen, das Serverprotokoll die Arbeiterdiagnosen.

Worker bei Dienstbereitschaft [8020], am ersten 4.000er-Punkt [8020, 8029, 8030, 8031], am Ende [8020, 8029, 8030, 8031]. Beobachtete Identitäten mit erster/letzter Sichtung in Sekunden und Startzeit {'8020': [0.044001, 1004.791904, 'Mon Dec 28 02:51:31 2026'], '8029': [5.090522, 1004.791904, 'Mon Dec 28 02:51:31 2026'], '8030': [5.090522, 1004.791904, 'Mon Dec 28 02:51:31 2026'], '8031': [5.090522, 1004.791904, 'Mon Dec 28 02:51:31 2026']}.

Port 22060 nach dem Ende ohne Listener, übrige PIDs der Servergruppe []. Serverexit -15 nach geplantem Stopp.

Leseregel angewendet auf footprint.
- PID 8020, ab 20.000 Vorbereitungen 29.157 bis 33.110 MiB, Spanne 3.953 MiB, Ende minus Anfang -0.703 MiB.
  - Maximum 33.110 MiB bei 68,000 (823.4 s), grösster Anstieg zwischen zwei Messpunkten 3.953 MiB.
- PID 8029, ab 20.000 Vorbereitungen 28.641 bis 31.423 MiB, Spanne 2.781 MiB, Ende minus Anfang -0.250 MiB.
  - Maximum 31.423 MiB bei 24,000 (296.5 s), grösster Anstieg zwischen zwei Messpunkten 2.422 MiB.
- PID 8030, ab 20.000 Vorbereitungen 28.407 bis 30.798 MiB, Spanne 2.391 MiB, Ende minus Anfang -0.812 MiB.
  - Maximum 30.798 MiB bei 32,000 (395.8 s), grösster Anstieg zwischen zwei Messpunkten 2.141 MiB.
- PID 8031, ab 20.000 Vorbereitungen 28.688 bis 31.719 MiB, Spanne 3.031 MiB, Ende minus Anfang -0.344 MiB.
  - Maximum 31.719 MiB bei 24,000 (296.5 s), grösster Anstieg zwischen zwei Messpunkten 2.578 MiB.

| Vorbereitungen | Sekunden | Worker-RSS nach PID (MiB) | Worker-RSS Σ | Server-RSS | Worker-Footprint nach PID (MiB) | Worker-Footprint Σ | Server-Footprint |
| ---: | ---: | --- | ---: | ---: | --- | ---: | ---: |
| 0 | 0.05 | 8020=94.000 | — | 28.250 | 8020=32.001 | — | 7.485 |
| 4,000 | 48.93 | 8020=115.234 / 8029=115.125 / 8030=111.734 / 8031=114.391 | 456.484 | 48.906 | 8020=37.876 / 8029=37.344 / 8030=41.907 / 8031=36.876 | 154.003 | 27.047 |
| 8,000 | 95.25 | 8020=118.906 / 8029=115.391 / 8030=114.906 / 8031=119.797 | 469.000 | 49.703 | 8020=32.298 / 8029=33.110 / 8030=32.688 / 8031=31.032 | 129.128 | 25.297 |
| 12,000 | 146.15 | 8020=119.172 / 8029=115.984 / 8030=116.297 / 8031=121.234 | 472.688 | 50.016 | 8020=30.766 / 8029=29.563 / 8030=31.469 / 8031=30.704 | 122.503 | 24.094 |
| 16,000 | 195.61 | 8020=120.875 / 8029=117.453 / 8030=119.734 / 8031=121.547 | 479.609 | 50.047 | 8020=30.423 / 8029=30.485 / 8030=33.876 / 8031=29.266 | 124.049 | 23.922 |
| 20,000 | 245.29 | 8020=121.078 / 8029=118.016 / 8030=120.625 / 8031=121.594 | 481.312 | 50.234 | 8020=29.985 / 8029=29.001 / 8030=29.219 / 8031=29.141 | 117.346 | 23.876 |
| 24,000 | 296.52 | 8020=121.984 / 8029=123.469 / 8030=121.438 / 8031=124.953 | 491.844 | 50.344 | 8020=30.391 / 8029=31.423 / 8030=28.954 / 8031=31.719 | 122.487 | 23.813 |
| 28,000 | 346.30 | 8020=122.359 / 8029=123.859 / 8030=121.484 / 8031=125.984 | 493.688 | 50.344 | 8020=30.344 / 8029=28.798 / 8030=28.657 / 8031=29.954 | 117.753 | 23.735 |
| 32,000 | 395.82 | 8020=122.625 / 8029=124.969 / 8030=124.406 / 8031=126.188 | 498.188 | 50.359 | 8020=29.626 / 8029=28.798 / 8030=30.798 / 8031=28.938 | 118.159 | 23.735 |
| 36,000 | 445.94 | 8020=122.750 / 8029=125.797 / 8030=124.562 / 8031=126.250 | 499.359 | 50.391 | 8020=29.391 / 8029=29.110 / 8030=28.579 / 8031=28.907 | 115.987 | 23.610 |
| 40,000 | 494.88 | 8020=122.750 / 8029=125.797 / 8030=124.562 / 8031=126.578 | 499.688 | 50.484 | 8020=29.344 / 8029=28.719 / 8030=28.548 / 8031=29.235 | 115.846 | 23.704 |
| 44,000 | 544.48 | 8020=122.750 / 8029=126.094 / 8030=124.562 / 8031=126.609 | 500.016 | 50.484 | 8020=29.219 / 8029=28.704 / 8030=28.516 / 8031=28.907 | 115.346 | 23.610 |
| 48,000 | 593.60 | 8020=123.062 / 8029=126.109 / 8030=124.750 / 8031=129.078 | 503.000 | 50.672 | 8020=29.219 / 8029=28.719 / 8030=28.516 / 8031=31.079 | 117.534 | 23.610 |
| 52,000 | 644.00 | 8020=123.156 / 8029=126.234 / 8030=125.359 / 8031=129.562 | 504.312 | 50.672 | 8020=29.298 / 8029=28.813 / 8030=29.048 / 8031=28.985 | 116.143 | 23.594 |
| 56,000 | 693.80 | 8020=123.172 / 8029=126.359 / 8030=125.656 / 8031=130.672 | 505.859 | 50.688 | 8020=29.204 / 8029=28.641 / 8030=28.860 / 8031=29.641 | 116.346 | 23.547 |
| 60,000 | 744.17 | 8020=123.172 / 8029=126.375 / 8030=125.859 / 8031=130.672 | 506.078 | 50.688 | 8020=29.173 / 8029=28.641 / 8030=29.032 / 8031=28.719 | 115.565 | 23.547 |
| 64,000 | 792.73 | 8020=123.172 / 8029=126.594 / 8030=127.266 / 8031=130.875 | 507.906 | 50.703 | 8020=29.157 / 8029=28.735 / 8030=30.391 / 8031=28.751 | 117.034 | 23.563 |
| 68,000 | 823.38 | 8020=127.125 / 8029=126.625 / 8030=129.797 / 8031=131.906 | 515.453 | 51.219 | 8020=33.110 / 8029=28.735 / 8030=29.641 / 8031=28.907 | 120.393 | 23.876 |
| 72,000 | 841.86 | 8020=127.172 / 8029=126.672 / 8030=129.797 / 8031=131.906 | 515.547 | 51.250 | 8020=29.282 / 8029=28.782 / 8030=28.501 / 8031=28.719 | 115.284 | 23.907 |
| 76,000 | 860.35 | 8020=127.250 / 8029=126.672 / 8030=129.844 / 8031=131.906 | 515.672 | 51.250 | 8020=29.329 / 8029=28.782 / 8030=28.548 / 8031=28.719 | 115.378 | 23.579 |
| 80,000 | 879.02 | 8020=127.469 / 8029=126.734 / 8030=130.141 / 8031=131.984 | 516.328 | 51.375 | 8020=29.469 / 8029=28.735 / 8030=28.798 / 8031=28.798 | 115.799 | 23.704 |
| 84,000 | 898.14 | 8020=127.844 / 8029=127.578 / 8030=130.266 / 8031=132.438 | 518.125 | 52.125 | 8020=29.798 / 8029=29.579 / 8030=28.610 / 8031=29.219 | 117.206 | 24.454 |
| 88,000 | 923.77 | 8020=128.609 / 8029=127.578 / 8030=131.297 / 8031=132.438 | 519.922 | 52.141 | 8020=30.251 / 8029=28.844 / 8030=29.548 / 8031=29.157 | 117.799 | 23.641 |
| 92,000 | 942.23 | 8020=128.609 / 8029=127.578 / 8030=131.297 / 8031=132.438 | 519.922 | 52.141 | 8020=29.219 / 8029=28.719 / 8030=28.532 / 8031=28.688 | 115.159 | 23.641 |
| 96,000 | 968.77 | 8020=128.703 / 8029=128.281 / 8030=131.453 / 8031=132.594 | 521.031 | 52.219 | 8020=29.235 / 8029=29.423 / 8030=28.548 / 8031=28.844 | 116.049 | 23.719 |
| 100,000 | 1004.60 | 8020=133.391 / 8029=133.344 / 8030=133.031 / 8031=133.938 | 533.703 | 52.328 | 8020=29.282 / 8029=28.751 / 8030=28.407 / 8031=28.798 | 115.237 | 23.704 |
