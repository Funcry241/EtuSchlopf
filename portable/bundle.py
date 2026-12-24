from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
def bundle(root,engine,out):
    with ZipFile(out,'x',ZIP_DEFLATED,compresslevel=3) as z:
        z.write(engine,'etuschlopf_engine.exe')
        for name in ['docs/normative_sources/musicxml','docs/licenses','docs/THIRD_PARTY_NOTICES.md','docs/license_inventory.md','docs/license_inventory.json','LICENSE']:
            p=root/name
            if not p.exists(): raise FileNotFoundError(p)
            for f in sorted(p.rglob('*')) if p.is_dir() else [p]:
                if f.is_file(): z.write(f,f.relative_to(root).as_posix())
