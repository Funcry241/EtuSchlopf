# Exakte Checkpoint58-Nachfolger für IR15, IR18 und IR14

Dieser Kodex-Take auf r2039 nimmt zwei konkrete Nachfolgebilder der InitialRender-Stufe in den bestehenden Checkpoint58-Prüfer auf. Der Laufzeitquellstand bleibt bytegleich. Die Aktivierung ist jeweils ein eigener Take.

- C zieht die Aufrufe zum produktiven Schreiben in IR15 und IR18 zurück. Die dafür geprüften Quellbytes werden erstmals nach der Annahme dieses Kodex-Takes in einer `MusicMutation` zugelassen. Der Rückzugsvertrag und die bestehende Prüfung der Schreibbefugnis gelten weiterhin.
- C2 ergänzt nach C den vorhandenen Rollenlesebeleg an der IR14-Aufrufstelle. Ein `GovernedChange` darf das genaue Stufenbild nur zusammen mit dem dazugehörigen Writer-Bild einführen. Unveränderte Stufenbilder dürfen zwischen C und C2 in anderen Takes mitfahren.

Alle übrigen Dateien der bisherigen Checkpoint58-Bindung behalten ihre exakten Vorgaben. Die Zulassung akzeptiert weder Teilbilder noch die Rückkehr zu einem früheren Bild und ersetzt keine Korpusabnahme.
