from probe import *
from bundle import bundle
target=Path(os.environ['RUNNER_TEMP'])/'build'
os.environ['CARGO_TARGET_DIR']=str(target)
compiler=subprocess.check_output(['rustc','-vV'],text=True)
need('host: x86_64-pc-windows-msvc' in compiler and '88d9e12ae178fab0fb5cc050a94da85685d449ea' in compiler,'Rust 1.98.0')
def cargo(action,*args):
    subprocess.run(['cargo',action,'--locked',*args],check=True)
cargo('build','--profile','strict','--bin','etuschlopf')
runtime=target/'runtime.zip'
bundle(Path.cwd(),target/'strict/etuschlopf.exe',runtime)
os.environ['ETUSCHLOPF_BUNDLE_ZIP']=str(runtime)
for action in ['test','build']:
    cargo(action,'--release','--manifest-path','portable/Starter/Cargo.toml')
out=Path('dist')
out.mkdir()
shutil.copyfile(target/'release/etuschlopf_windows_download.exe',out/'EtuSchlopf-Windows-x64-r2272.exe')
