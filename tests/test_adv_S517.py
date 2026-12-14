"""S517 adversary: a WIT resolution failure must not satisfy the fake guard's test."""
import os
import shutil
import tempfile
import unittest
from unittest.mock import patch

import preview_judge


class AdvS517(unittest.TestCase):
    def test_adv_S517_resolve_failure_reads_as_guard_verdict(self):
        with tempfile.TemporaryDirectory() as tmp:
            shutil.copy2(os.path.join(preview_judge.ROOT, 'mod.toml'), tmp)
            shutil.copytree(os.path.join(preview_judge.ROOT, 'fake', 'wit'),
                            os.path.join(tmp, 'fake', 'wit'))
            shutil.copytree(os.path.join(preview_judge.ROOT, 'wit', 'deps', 'gateway'),
                            os.path.join(tmp, 'fake', 'wit', 'deps', 'gateway'))
            shutil.copy2(os.path.join(preview_judge.ROOT, 'fake', 'mod.toml'),
                         os.path.join(tmp, 'fake'))
            with open(os.path.join(tmp, 'fake', 'wit', 'relay.wit'), 'w') as f:
                f.write('package mods:system-one@0.1.0;\n'
                        'world relay { import mods:gateway/send@9.9.9; }\n')
            world = os.path.join(tmp, 'fake', 'wit', 'world.wit')
            with open(world) as f:
                original = f.read()
            with open(world, 'w') as f:
                f.write(original.replace('world system-one {',
                                         'world system-one { include relay;'))
            with patch.object(preview_judge, 'ROOT', tmp), \
                 patch.object(preview_judge, 'assert_declared_imports'), \
                 patch.object(preview_judge, 'assert_component_imports'):
                with self.assertRaises(AssertionError) as caught:
                    preview_judge.manifests()
            self.assertNotRegex(str(caught.exception), 'gateway',
                                'a wasm-tools failure satisfies test_adv_S510 AC1')
