import os
import sys
import unittest

VISION_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if VISION_DIR not in sys.path:
    sys.path.insert(0, VISION_DIR)

from academy import ACADEMY_LESSONS, MozziAcademySession
from gestures import ChordDetection


class TestMozziAcademy(unittest.TestCase):
    def test_orientation_mismatch_triggers_specific_mozzi_diagnosis(self):
        session = MozziAcademySession(celebration_duration=0.4)
        session.start_lesson("ch2_l1", now=1.0)  # Step 0: A (up), Step 1: Am (down)

        det_a_maj = ChordDetection(6, "La", 0.95, "up", 9, False, "La Maior", "A", [45, 69, 73, 76], "up")
        det_a_min = ChordDetection(6, "La", 0.95, "down", 9, True, "La Menor", "Am", [45, 69, 72, 76], "down")

        # Complete Step 0 (A Major)
        session.observe(det_a_maj, None, False, now=2.0)
        self.assertEqual(session.phase, "CELEBRATING")
        session.tick(now=2.5)
        self.assertEqual(session.phase, "WAITING")
        self.assertEqual(session.get_expected_step().label, "Am")

        # Hold wrong orientation (A Major instead of Am) for >0.38s -> Mozzi diagnoses exact orientation mistake!
        session.observe(det_a_maj, None, False, now=3.0)
        session.observe(det_a_maj, None, False, now=3.45)
        self.assertEqual(session.mozzi_mood, "coaching")
        self.assertIn("pra BAIXO", session.mozzi_line)

        # Second repeated mistake on the same transition triggers empathetic 'sad' mood!
        det_c_maj = ChordDetection(1, "Do", 0.95, "up", 0, False, "Do Maior", "C", [48, 60, 64, 67], "up")
        session.observe(det_c_maj, None, False, now=3.6)
        session.observe(det_c_maj, None, False, now=4.05)
        self.assertEqual(session.mozzi_mood, "sad")

        # Now play Am correctly
        session.observe(det_a_min, None, False, now=4.5)
        self.assertEqual(session.phase, "CELEBRATING")
        self.assertTrue(session.hit_minor)

    def test_left_hand_cutoff_and_pulse_lessons_complete_cleanly(self):
        # Chapter 3 Lesson 1: Cutoff sweep
        s1 = MozziAcademySession(celebration_duration=0.2)
        s1.start_lesson("ch3_l1", now=0.0)
        t = 1.0
        for val in (0.20, 0.85, 0.18, 0.88):
            s1.observe(None, left_cutoff=val, left_pulsed=False, now=t)
            self.assertEqual(s1.phase, "CELEBRATING")
            t += 0.3
            s1.tick(now=t)
            t += 0.3
        self.assertEqual(s1.phase, "COMPLETED")
        self.assertEqual(s1.completion_seq, 1)

        # Chapter 3 Lesson 2: 4 vertical pulses
        s2 = MozziAcademySession(celebration_duration=0.2)
        s2.start_lesson("ch3_l2", now=0.0)
        t = 1.0
        for _ in range(4):
            s2.observe(None, left_cutoff=0.5, left_pulsed=True, now=t)
            self.assertEqual(s2.phase, "CELEBRATING")
            t += 0.3
            s2.tick(now=t)
            t += 0.3
        self.assertEqual(s2.phase, "COMPLETED")
        self.assertEqual(s2.completion_seq, 1)

    def test_all_lessons_have_valid_steps_and_telemetry_schema(self):
        s = MozziAcademySession()
        for lesson in ACADEMY_LESSONS:
            s.start_lesson(lesson.id, now=0.0)
            self.assertGreaterEqual(len(lesson.steps), 4)
            tel = s.to_telemetry(0.0)
            self.assertEqual(tel["lesson_id"], lesson.id)
            self.assertIn("mozzi_mood", tel)
            self.assertIn("completion_seq", tel)


if __name__ == "__main__":
    unittest.main()
