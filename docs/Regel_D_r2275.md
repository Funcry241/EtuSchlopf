# Regel D · Ein Kopf mit zwei Hälsen

Regel D gilt nur für den Druck. Der gehaltene tiefste Ton eines Schlags eröffnet zugleich die Begleitfigur darüber. Er behält seinen Viertelhals und bekommt einen zweiten Hals in Gegenrichtung am Balken der Figur. Die Pause am Anfang der Figur entfällt. Master, Tonhöhen, Dauern, Einsätze, Stimmen und Systeme bleiben gleich.

Alle Bedingungen müssen erfüllt sein, sonst bleibt der bisherige Satz:

1. Der Kopf steht allein, trägt keinen Bogen und dauert genau einen Schlag, kürzer als eine Halbe.
2. Solange er klingt, klingt in beiden Systemen nichts darunter oder auf gleicher Höhe. Eine gehaltene Melodie über ihrer Begleitung ist dadurch ausgeschlossen.
3. Im selben System gibt es im Schlag genau eine weitere Stimme. Sie füllt den Rest des Schlags ohne Lücke mit genau einer Balkengruppe.
4. Der fehlende erste Wert ist einfach und nicht länger als sein Nachbar.
5. Die Figur bleibt innerhalb von zwei Oktaven über dem Kopf. Darüber ist die Pause lesbarer.
6. Der gehaltene Hals zeigt abwärts, die Figur aufwärts.

`satz_z1_doppelhals.rs` liest die Rollen aus dem Plan. `satz_z3_doppelhals.rs` belegt sie erneut und prüft Fuß, Seite, Spitze, Ebenen und Haken an der fertigen Seite. `satz_z5_neigung.rs` rechnet den Kopf als erstes Mitglied der Gruppe mit.
