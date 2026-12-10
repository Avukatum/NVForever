import importlib.util
import pathlib
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = pathlib.Path(__file__).resolve().parent
def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + '.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

changes = load('changes')
verify = load('verify')

class Controls(unittest.TestCase):
    def test_paths_trigger_guests_toolchain_fixtures_and_workflow(self):
        for path in ['crates/fnv-codemod/js-host/src/lib.rs', 'crates/nvforever-codemod/wit-v02/world.wit',
                     'crates/fnv-codemod/tests/fixtures/new/Cargo.lock', 'new/guest.wasm', 'rust-toolchain.toml',
                     '.github/workflows/ci.yml', 'tools/codemod_wasm/build.sh', 'examples/codemods/cape/test-component.wasm']:
            self.assertTrue(changes.relevant(path), path)
        for path in ['engine/nvforever/src/main.rs', 'docs/readme.md', 'examples/codemods/bounty/README.md', 'examples/codemods/bounty/kiosk.glb']:
            self.assertFalse(changes.relevant(path), path)

    def test_bytes_compare_fails_on_drift(self):
        self.assertTrue(verify.compare(b'wasm', b'wasm')['identical'])
        self.assertFalse(verify.compare(b'wasm', b'wasM')['identical'])

    def test_notice_mapping_rejects_missing_terms_and_bad_source(self):
        lock = '[[package]]\nname="foldhash"\nversion="0.2.0"\nchecksum="' + verify.FOLDHASH_ARCHIVE_SHA + '"\n'
        result = verify.check_notice(b'no terms', lock, b'not the license', b'not the exception')
        self.assertTrue(result['foldhash_lock_checksum'])
        self.assertFalse(result['foldhash_source_license_hash'])
        self.assertFalse(result['foldhash_notice_and_full_text'])
        self.assertFalse(result['llvm_exception_full_text'])

    def test_notice_mapping_accepts_complete_verified_fixture(self):
        lock = '[[package]]\nname="foldhash"\nversion="0.2.0"\nchecksum="' + verify.FOLDHASH_ARCHIVE_SHA + '"\n'
        license_bytes = b'test license text'
        exception = b'example LLVM exception'
        notice = b'foldhash\n' + license_bytes + b'\n' + exception
        with patch.object(verify, 'FOLDHASH_LICENSE_SHA', verify.sha(license_bytes)), patch.object(verify, 'LLVM_EXCEPTION_SHA', verify.sha(exception)):
            self.assertTrue(all(verify.check_notice(notice, lock, license_bytes, exception).values()))

    def test_verifier_end_to_end_success_drift_and_unknown_fixture(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            tracked = 'crates/fnv-codemod/assets/js_host.wasm'
            for path, content in {
                tracked: b'good-wasm',
                'crates/fnv-codemod/assets/SCRIPT-HOST-NOTICES.md': b'foldhash\nlicense\nexception',
                'crates/fnv-codemod/js-host/Cargo.lock': ('[[package]]\nname="foldhash"\nversion="0.2.0"\nchecksum="' + verify.FOLDHASH_ARCHIVE_SHA + '"\n').encode(),
                'tools/codemod_wasm/llvm-exception.txt': b'exception',
                'output/js_host.wasm': b'good-wasm', 'fold-license': b'license',
            }.items():
                dest = root/path
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(content)
            args = ['verify.py', '--built', str(root/'output'), '--foldhash-license', str(root/'fold-license'), '--report', str(root/'report.json')]
            with patch.object(verify, 'ROOT', root), patch.object(verify, 'ARTIFACTS', {'js_host.wasm': tracked}), \
                 patch.object(verify, 'FOLDHASH_LICENSE_SHA', verify.sha(b'license')), patch.object(verify, 'LLVM_EXCEPTION_SHA', verify.sha(b'exception')), \
                 patch.object(sys, 'argv', args), patch.object(verify.subprocess, 'check_output', return_value=tracked.encode()+b'\0'):
                self.assertEqual(verify.main(), 0)
                (root/'output/js_host.wasm').write_bytes(b'drift')
                self.assertEqual(verify.main(), 1)
                (root/'output/js_host.wasm').write_bytes(b'good-wasm')
                with patch.object(verify.subprocess, 'check_output', return_value=tracked.encode()+b'\0crates/fnv-codemod/tests/fixtures/new/unknown.wasm\0'):
                    self.assertEqual(verify.main(), 1)

if __name__ == '__main__':
    unittest.main()
