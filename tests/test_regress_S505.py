import os, shutil, tempfile, unittest
from unittest.mock import patch
import preview_judge

class RegressS505(unittest.TestCase):
    def test_regress_S505_unused_world_import(self):
        root = preview_judge.ROOT
        with tempfile.TemporaryDirectory() as tmp:
            for name in ('mod.toml', 'logic.wasm'):
                shutil.copy(os.path.join(root, name), tmp)
            shutil.copytree(os.path.join(root, 'wit'), os.path.join(tmp, 'wit'))
            shutil.copytree(os.path.join(root, 'fake', 'wit'), os.path.join(tmp, 'fake', 'wit'))
            world = os.path.join(tmp, 'wit', 'world.wit')
            text = open(world).read().replace(
                '  import mods:gateway/send@0.1.0;\n',
                '  import mods:gateway/send@0.1.0;\n  import\n    watane:host/host-info@0.2.0;\n')
            open(world, 'w').write(text)
            with patch.object(preview_judge, 'ROOT', tmp):
                with self.assertRaisesRegex(AssertionError, 'host-info'):
                    preview_judge.manifests()
