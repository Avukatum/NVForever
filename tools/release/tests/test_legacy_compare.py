"""E024 launcher contract without a GPU, an installation or a real save."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class Compare(unittest.TestCase):
    def setUp(self):
        fixture = tempfile.TemporaryDirectory()
        self.addCleanup(fixture.cleanup)
        root = Path(fixture.name)
        for directory in ("game dir", "schemas/nif", "schemas/fnv", "schemas/script", "lang"):
            (root / directory).mkdir(parents=True)
        for file in ("schemas/script/functions.json", "lang/ru.toml"):
            (root / file).touch()
        self.save = root / "save copy.nvfsave"
        self.save.write_bytes(b"fixture")
        (root / "manifest.txt").write_text("experiment=E024\n")
        self.script = root / "run-legacy-gl.sh"
        shutil.copyfile(Path(__file__).parents[1] / self.script.name, self.script)
        binary = root / "nvforever-gl"
        binary.write_text("""#!/bin/bash
echo "effective=$NVF_LEGACY_DEPTH/$NVF_LEGACY_SEPARATE_LAND/$NVF_LEGACY_GPU_PASSES/$NVF_LEGACY_TRANSPARENT_DETAIL"
echo "premul=$NVF_LEGACY_PREMUL_LIT home=${NVF_LEGACY_HOME_TIMING:-0}"
printf 'arg=%s\\n' "$@"
exit 42
""")
        binary.chmod(0o755)
        (root / "SHA256SUMS.txt").write_text(f"{hashlib.sha256(binary.read_bytes()).hexdigest()}  nvforever-gl\n")

    def launch(self, **env):
        return subprocess.run(
            ["bash", self.script, self.script.parent / "game dir"],
            env={"PATH": os.environ["PATH"], **env}, text=True,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        )

    def test_play(self):
        ordinary = self.launch()
        self.assertEqual(ordinary.returncode, 42, ordinary.stdout)
        self.assertIn("effective=e022/1/0/0", ordinary.stdout)
        self.assertIn("arg=--menu", ordinary.stdout)
        for mode, effective in {"R": "e022/0/0/0", "L": "e022/1/0/0",
                                "P": "e022/0/1/1", "D": "e023/0/0/0"}.items():
            run = self.launch(NVF_LEGACY_COMPARE=mode, NVF_LEGACY_SAVE=str(self.save),
                              NVF_LEGACY_GPU_PASSES="1", NVF_LEGACY_DEPTH="early", NVF_LEGACY_PREMUL_LIT="1")
            self.assertEqual(run.returncode, 42, run.stdout)
            self.assertIn("effective=" + effective, run.stdout)
            self.assertIn("premul=0 home=0", run.stdout)
            self.assertIn(hashlib.sha256(b"fixture").hexdigest(), run.stdout)
            self.assertIn(f"arg=--load\narg={self.save}\n", run.stdout)
            self.assertNotIn("arg=--menu", run.stdout)

    def test_e025_home_control_and_experiment(self):
        for premul in ("0", "1"):
            run = self.launch(NVF_LEGACY_HOME_TIMING="1", NVF_LEGACY_HOME_SAVE=str(self.save),
                              NVF_LEGACY_PREMUL_LIT=premul)
            self.assertEqual(run.returncode, 42, run.stdout)
            self.assertIn("effective=e022/1/0/0", run.stdout)
            self.assertIn(f"premul={premul} home=1", run.stdout)
            self.assertIn(hashlib.sha256(b"fixture").hexdigest(), run.stdout)
            self.assertIn(f"arg=--play\narg=--load\narg={self.save}\n", run.stdout)
            self.assertNotIn("arg=--menu", run.stdout)

    def test_e025_home_invalid_inputs(self):
        for env in (
            {"NVF_LEGACY_HOME_TIMING": "1"},
            {"NVF_LEGACY_HOME_SAVE": str(self.save)},
            {"NVF_LEGACY_HOME_TIMING": "1", "NVF_LEGACY_HOME_SAVE": "/absent.nvfsave"},
            {"NVF_LEGACY_HOME_TIMING": "1", "NVF_LEGACY_HOME_SAVE": str(self.save),
             "NVF_LEGACY_COMPARE": "R", "NVF_LEGACY_SAVE": str(self.save)},
            {"NVF_LEGACY_HOME_TIMING": "1", "NVF_LEGACY_HOME_SAVE": str(self.save), "NVF_RENDERER": "modern"},
        ):
            run = self.launch(**env)
            self.assertEqual(run.returncode, 2, run.stdout)
            self.assertNotIn("effective=", run.stdout)

    def test_invalid_input_never_falls_through_to_menu(self):
        for mode, save in [("R", ""), ("", self.save), ("X", self.save), ("R", "relative.nvfsave")]:
            run = self.launch(NVF_LEGACY_COMPARE=mode, NVF_LEGACY_SAVE=str(save))
            self.assertEqual(run.returncode, 2, run.stdout)
            self.assertNotIn("effective=", run.stdout)


if __name__ == "__main__":
    unittest.main()
