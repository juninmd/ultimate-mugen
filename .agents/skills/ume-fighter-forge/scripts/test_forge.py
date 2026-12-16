import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from PIL import Image

from forge import build, check_counts, load_spec, shot_list
from forge_art import check_art, normalize

EXAMPLE = os.path.join(HERE, "..", "examples", "kael.toml")


def frame_poses(doc):
    for anim in doc["anims"].values():
        for frame in anim["frames"]:
            if isinstance(frame, str):
                yield frame.split("*")[0]
            elif isinstance(frame.get("pose"), str):
                yield frame["pose"]


class ForgeTest(unittest.TestCase):
    def setUp(self):
        self.spec = load_spec(EXAMPLE)
        self.doc = build(self.spec)

    def test_example_meets_the_roster_floor_without_input_clashes(self):
        kinds, projectiles, problems = check_counts(self.doc)
        self.assertEqual(problems, [])
        self.assertGreaterEqual(projectiles, 3)

    def test_every_pose_an_animation_plays_is_on_the_shot_list(self):
        shots = {name for name, _, _, _ in shot_list(self.spec)}
        missing = sorted(set(frame_poses(self.doc)) - shots)
        self.assertEqual(missing, [])

    def test_hits_land_on_frames_that_exist(self):
        for move in self.doc["moves"]:
            frames = self.doc["anims"][move["anim"]]["frames"]
            for hit in move.get("hits", []):
                self.assertTrue(2 <= hit["at"] <= len(frames), f"{move['id']} hit at {hit['at']}")

    def test_ultimate_and_first_special_follow_the_roster_rules(self):
        ult = [m for m in self.doc["moves"] if m["id"].startswith("ult_")]
        self.assertEqual(len(ult), 1)
        self.assertEqual((ult[0]["cost"], ult[0]["input"]), (3000, "~D, DF, F, D, DF, F, x+y"))
        first = next(m for m in self.doc["moves"] if m["kind"] == "special")
        self.assertEqual(first["input"], "~D, DF, F, x")
        self.assertIn("projectile", first)

    def test_spec_must_open_with_a_quarter_circle_punch(self):
        with open(EXAMPLE, encoding="utf-8") as source, tempfile.NamedTemporaryFile("w", suffix=".toml", delete=False) as f:
            f.write(source.read().replace('id = "flare_shot"', 'id = "flare_shot"\nmotion = "qcb"', 1))
        with self.assertRaises(SystemExit):
            load_spec(f.name)
        os.unlink(f.name)

    def test_normalize_puts_feet_on_the_floor_and_rejects_clipping(self):
        with tempfile.TemporaryDirectory() as src, tempfile.TemporaryDirectory() as out:
            img = Image.new("RGB", (300, 500), (255, 255, 255))
            img.paste((20, 30, 40), (100, 50, 200, 450))
            img.save(os.path.join(src, "idle0.png"))
            normalize(src, out, [("idle0", 1.0, "", "core")], "ratio", None)
            box = Image.open(os.path.join(out, "idle0.png")).getchannel("A").getbbox()
            self.assertEqual((box[3], box[3] - box[1]), (392, 320))
            wide = Image.new("RGB", (600, 120), (255, 255, 255))
            wide.paste((20, 30, 40), (20, 20, 580, 100))
            wide.save(os.path.join(src, "lie.png"))
            with self.assertRaises(SystemExit):
                normalize(src, out, [("lie", 0.3, "", "core")], "ratio", None)

    def test_art_check_flags_missing_and_repeated_attack_poses(self):
        with tempfile.TemporaryDirectory() as folder:
            pose = Image.new("RGBA", (400, 400))
            pose.paste((20, 30, 40, 255), (160, 72, 240, 392))
            for name in ("jab0", "jab1", "jab2"):
                pose.save(os.path.join(folder, name + ".png"))
            shots = [("jab0", 1.0, "", "normal"), ("jab1", 1.0, "", "normal"), ("jab2", 1.0, "", "normal"), ("jab3", 1.0, "", "normal")]
            self.assertEqual(check_art(folder, shots, False), 1)


if __name__ == "__main__":
    unittest.main()
