import os,hashlib,subprocess,tempfile,shutil,json,re,sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from version import REV, NAME
HERE=Path(__file__).resolve().parent
def sha(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
def need(ok,msg):
    if not ok: raise RuntimeError(msg)
def invoke(exe,wd,args,fail=False):
    env=os.environ.copy()
    for k in list(env):
        if k.upper().startswith(('ETUSCHLOPF','MUSESCORE','ETU_')): del env[k]
    env['PATH']=str(Path(os.environ['SYSTEMROOT'])/'System32') if os.name=='nt' else '/nonexistent'
    env['TMP']=env['TEMP']=env['TMPDIR']=str(wd)
    r=subprocess.run([exe,*args],cwd=wd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=1200)
    log=r.stdout.decode('utf-8','replace')
    need((r.returncode!=0)==fail, str(args)+' '+log[-1250:])
    need(not list(wd.glob('EtuSchlopf-[0-9]*')), 'Temporärer Programmordner blieb zurück')
    return log
def test(exe,directory,case):
    name=case['name']
    with tempfile.TemporaryDirectory() as d:
        wd=Path(d).resolve()
        src=wd/(name+'.mid')
        shutil.copyfile(directory/src.name,src)
        need(sha(src)==case['mid'],name+' MIDI')
        invoke(exe,wd,[src])
        folders=list((wd/'EtuSchlopf-Ergebnisse').iterdir())
        need(len(folders)==1,name+' Ordner')
        out=folders[0]
        for ext in ['mid','pdf','musicxml','render.musicxml']:
            need(sha(out/(name+'.'+ext))==case[ext],name+' '+ext)
        need(sha(src)==case['mid'], name+' Original')
        report=(out/(name+'.result.txt')).read_text(encoding='utf-8-sig')
        need('Ergebnis: OK' in report and ('PdfFileSha256 '+case['pdf']) in report and
             re.search('RustPdfPrint: status=verified pages='+str(case['pages'])+r' .*sha256='+case['pdf'],report),name+' Druckbeleg')
        print('OK',name,flush=True)
        return case
def corpus(exe,directory,jobs=1):
    cases=json.loads((HERE/'reference.json').read_text(encoding='utf8'))
    need(len({c['name'] for c in cases})==len(cases)==16 and sum(c['pages'] for c in cases)==86,'Unvollständige Referenz')
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        checks=[pool.submit(test,exe,directory,c) for c in cases]
        for case,check in zip(cases,checks):
            if check.exception(): print(case['name'], str(check.exception())[-1100:],flush=True)
        return [check.result() for check in checks]

def smoke(exe,inputs):
    with tempfile.TemporaryDirectory() as d:
        wd=Path(d).resolve()
        version=invoke(exe,wd,['--version'])
        need(f'EtuSchlopf {REV} ·' in version and '0.10.1839' in version,'Version')
        need('PDF' in invoke(exe,wd,['--help']),'Hilfe')
        invoke(exe,wd,['fehlt.midi'],True)
        invoke(exe,wd,['Test.exe'],True)
        need(not (wd/'EtuSchlopf-Ergebnisse').exists(),'Ausgaben bei ungültiger Eingabe')
        folder=wd/'Mein Test ü'
        folder.mkdir()
        src=folder/'Übung Nr. 1.midi'
        shutil.copyfile(inputs/'Chopin_op10_no3_p01.mid',src)
        original=sha(src)
        invoke(exe,wd,[src,'--no-pdf'])
        base=folder/'EtuSchlopf-Ergebnisse'
        need(len(list(base.glob('*/*.musicxml')))>=1 and not list(base.glob('*/*.pdf')),'Ohne PDF')
        previous={p:sha(p) for p in base.glob('*/*') if p.is_file()}
        invoke(exe,wd,[src])
        need(len(list(base.iterdir()))==2 and len(list(base.glob('*/*.pdf')))==1,'Wiederholung')
        need(sha(src)==original and all(sha(p)==h for p,h in previous.items()),'Original oder alter Lauf verändert')
        print('OK · Hilfe, Version, Ablehnung, Umlaute, .midi, nur XML, Wiederholung')
