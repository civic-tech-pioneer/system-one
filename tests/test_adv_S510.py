"""F-MAKE-1, F-KEY-1: the fake must not acquire gateway authority."""
import os
import shutil
import tempfile
import unittest
from unittest.mock import patch

import preview_judge


class FakeGatewayGuard(unittest.TestCase):
    def test_ac1_adv_S510_fake_gateway_import_via_include(self):
        with tempfile.TemporaryDirectory() as tmp:
            shutil.copy2(os.path.join(preview_judge.ROOT, 'mod.toml'), tmp)
            shutil.copytree(os.path.join(preview_judge.ROOT, 'fake', 'wit'),
                            os.path.join(tmp, 'fake', 'wit'))
            shutil.copytree(os.path.join(preview_judge.ROOT, 'wit', 'deps', 'gateway'),
                            os.path.join(tmp, 'fake', 'wit', 'deps', 'gateway'))
            shutil.copy2(os.path.join(preview_judge.ROOT, 'fake', 'mod.toml'),
                         os.path.join(tmp, 'fake'))
            world = os.path.join(tmp, 'fake', 'wit', 'world.wit')
            with open(world) as f:
                original = f.read()
            with open(os.path.join(tmp, 'fake', 'wit', 'relay.wit'), 'w') as f:
                f.write('package mods:system-one@0.1.0;\n'
                        'world relay { import mods:gateway/send@0.1.0; }\n')
            with open(world, 'w') as f:
                f.write(original.replace('world system-one {',
                                         'world system-one { include relay;'))
            with open(world) as f:
                self.assertNotIn('mods:gateway/send', f.read())
            with patch.object(preview_judge, 'ROOT', tmp), \
                 patch.object(preview_judge, 'assert_declared_imports'), \
                 patch.object(preview_judge, 'assert_component_imports'):
                with self.assertRaisesRegex(AssertionError, 'gateway'):
                    preview_judge.manifests()

    def test_ac1_S517_gateway_import_via_dependency_world(self):
        with tempfile.TemporaryDirectory() as tmp:
            shutil.copy2(os.path.join(preview_judge.ROOT, 'mod.toml'), tmp)
            shutil.copytree(os.path.join(preview_judge.ROOT, 'fake', 'wit'),
                            os.path.join(tmp, 'fake', 'wit'))
            gateway = os.path.join(tmp, 'fake', 'wit', 'deps', 'gateway')
            shutil.copytree(os.path.join(preview_judge.ROOT, 'wit', 'deps', 'gateway'), gateway)
            shutil.copy2(os.path.join(preview_judge.ROOT, 'fake', 'mod.toml'),
                         os.path.join(tmp, 'fake'))
            with open(os.path.join(gateway, 'client.wit'), 'w') as f:
                f.write('package mods:gateway@0.1.0;\nworld client { import send; }\n')
            world = os.path.join(tmp, 'fake', 'wit', 'world.wit')
            with open(world) as f:
                original = f.read()
            with open(world, 'w') as f:
                f.write(original.replace('world system-one {',
                                         'world system-one { include mods:gateway/client@0.1.0;'))
            with patch.object(preview_judge, 'ROOT', tmp), \
                 patch.object(preview_judge, 'assert_declared_imports'), \
                 patch.object(preview_judge, 'assert_component_imports'):
                with self.assertRaisesRegex(AssertionError, 'fake imports gateway'):
                    preview_judge.manifests()

    def test_ac2_exact_fake_world_has_no_gateway(self):
        with patch.object(preview_judge, 'assert_declared_imports'), \
             patch.object(preview_judge, 'assert_component_imports'):
            preview_judge.manifests()


if __name__ == '__main__':
    unittest.main()
