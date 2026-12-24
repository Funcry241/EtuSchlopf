# Druckbild r2254

Grundlage ist r2253. Alle folgenden Eingriffe gelten werkunabhängig im eigenen Notensatz. Die Aufteilung auf Hände und Stimmen, die Tonartentscheidung und die klingenden Daten bleiben vorgelagert.

## Änderungen

- Bei mehreren Stimmen löst der Satz zuerst die Bedingungen der Köpfe, Hälse, Balken und sonstigen festen Teile. Bei gleicher Achse können einzelne Stimmen dieselbe Hilfslinie nutzen, wenn die übrigen festen Teile frei liegen. Er ordnet Vorzeichen und Verlängerungspunkte danach einzeln an. Jede verschobene Kontur behält ihren Glyphennachweis. Bei konkurrierenden Alterationen derselben Stufe erhalten auch gebundene Ziele ein sichtbares Zeichen. Die Prüfung des Bindungsvorgängers bleibt bestehen.
- Bei Schlüsselwechsel am Anfang einer neuen Zeile rückt der gültige Schlüssel an den Rand. Eine wiederholte Vorzeichnung folgt mit demselben Versatz. Vollständig stille Notenzeilen mit genau einer taktfüllenden Pause erhalten eine optische Mitte. Die nominale Taktlänge muss belegt sein. Zeitspalten bleiben über die entsprechend angepassten lokalen Versätze rekonstruierbar.
- Am rechten Taktrand trennt eine Reserve die letzte Spalte von der inneren Strichkante. Die Wunschbreite erhält zusätzlich einen von der Restdauer abhängigen Anteil.
- Oktavlinien führen ihre Richtung und Größe an jedem Zeilenwechsel in Klammern mit. Der Schriftzug ist Teil des Linienzugs. Der Nachweis prüft seine Striche vor den Strichen der Linie und ihrem Endhaken.
- Bei halben und ganzen Pausen außerhalb der Notenlinien erweitert eine kurze Linie die gemessene Fläche. Ihre Lage hängt davon ab, ob die Pause auf oder unter der Linie steht.
- Eingehende Haltebögen bekommen mehr Platz. Kurze Endstücke erhalten eine geringere Wölbung. Der Umbruch bewertet eine einzelne letzte Taktzeile mit drei zusätzlichen Kostenpunkten. Die Seitenzahl bleibt das erste Kriterium. Auf mehrzeiligen Innenseiten darf der Zeilenabstand bis zum 2,35-Fachen des Grundwerts steigen. Schlussseiten und feste Raster behalten ihre eigene Behandlung.

## Abgleich mit PR 126

Die vier Markdown-Dateien stammen unverändert aus Funcry241/EtuSchlopf, Commit 0283832e0738d8194da25cd33e768315546a13c4. Das Änderungsmanifest gehört zum aktuellen Take. Es bindet alle vier Dateien und die Quelländerungen.

Für die Lektüre der Mathematikseiten gelten folgende Ergänzungen.

- Abschnitt 6.9 beschreibt für die offene Vorzeichnung noch die frühere gemeinsame Schwelle. In r2253 prüft major_signature_saves für Dur 1 bis 6 Vorzeichen und eine strikt kleinere Zahl nötiger Zeichen in der Zielschreibung. Die Ersparnis von mindestens 25 Prozent und die Schranke von 115 Prozent des besten Vergleichswerts gelten für den Mollzweig. Profil und Schlussbass bleiben Voraussetzungen. Doppelte Alterationen verlangen eine direkte Auflösung oder die gleichzeitige Stütze durch Grundton und Quinte.
- Die Vergleichsfolge in 6.10 einschließlich des Terms 4 c_h + h_3 stimmt mit Cost::cmp in joint_reading_c3_course.rs überein.
- Die Grundformeln mit ◆ zu Zeitspalten, Akkordversatz, Balkenachse, Kurvenhüllen und Ausgabe beschreiben das Modell von r2253. Die gleichmäßige Restverteilung gilt bei Dehnung außerhalb der letzten Zeile. Die Angabe zur Bogenhöhe ist die Grundform. Bei verschiedenen Endhöhen zählt die außen liegende Höhe, und der Satz prüft auch alternative Bogenlagen.
- Ab r2254 ändern sich die Kosten in 6.13 für eine einzelne Schlusszeile mit nur einem Takt, die Höhe kurzer eingehender Haltebögen, die Breitenreserve am Taktende und der Umfang der starren Gruppe in 6.23. Für bewegliche Vorzeichen und Punkte wird keine globale Minimalbreite behauptet.
