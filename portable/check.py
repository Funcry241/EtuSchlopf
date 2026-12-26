from probe import *
from zipfile import ZipFile, ZIP_DEFLATED
tmp=Path(os.environ['RUNNER_TEMP'])
out=Path('dist').resolve()
exe=out/f'{NAME}.exe'
original=sha(exe)
cases=json.loads((HERE/'reference.json').read_text(encoding='utf8'))
with tempfile.TemporaryDirectory() as d:
    inputs=Path(d)
    with ZipFile(tmp/'proben.zip') as archive:
        for case in cases:
            name=case['name']+'.mid'
            (inputs/name).write_bytes(archive.read(name))
            need(sha(inputs/name)==case['mid'],name)
    (tmp/'proben.zip').unlink()
    results=corpus(exe,inputs,2)
    smoke(exe,inputs)
need(sha(exe)==original,'EXE geändert')
report=dict(revision=REV,commit=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),sha256=original,results=results,pages=sum(case['pages'] for case in results))
(out/f'Windows-Pruefnachweis-{REV}.json').write_text(json.dumps(report,indent=2,ensure_ascii=False),encoding='utf8')
with ZipFile(out/'Lizenzen.zip','x',ZIP_DEFLATED) as z,ZipFile(tmp/'build/runtime.zip') as src:
    for n in src.namelist():
        if n=='LICENSE' or n.startswith('docs/'): z.writestr(n,src.read(n))
with ZipFile(out/f'{NAME}.zip','x',ZIP_DEFLATED) as z:
    for f in (exe,out/'Lizenzen.zip',out/f'Windows-Pruefnachweis-{REV}.json'):
        z.write(f,f.name)
(out/'SHA256SUMS.txt').write_text(''.join(sha(f)+'  '+f.name+'\n' for f in sorted(out.iterdir())),encoding='utf8')
