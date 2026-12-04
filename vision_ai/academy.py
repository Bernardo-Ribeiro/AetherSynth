"""
AetherSynth Interactive Music Academy & Intelligent Offline Mozzi Coach
=======================================================================
Teaches complete beginners from zero musical knowledge:
  - Chapter 1: Stage Hand Gestures (Do..Si + Fist silence)
  - Chapter 2: Felt Music Theory (Major vs Minor, Sharps # & Flats b)
  - Chapter 3: Expression & Rhythm (Left-hand Cutoff Filter & Tap-Tempo Pulse)
  - Chapter 4: Full Song Repertoire (Pop, Groove, Jazz, Cinematic with S/A/B/C Rank)

MozziCoach inspects exact MLP shape vs orientation mismatch, transition errors,
combo streaks, and left-hand expression to deliver specific, friendly coaching
at 0 ms latency (100% offline).
"""

import time
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Tuple

from gestures import ChordDetection, SHAPE_CLASSES


@dataclass
class AcademyStep:
    kind: str  # "chord" | "fist" | "cutoff_low" | "cutoff_high" | "pulse"
    label: str  # Short pill label e.g. "C", "Am", "PUNHO", "FECHAR", "ABRIR", "PULSO"
    instruction: str  # Concise action cue
    root_pc: Optional[int] = None
    is_minor: bool = False
    shape_idx: int = 1
    arrow_dir: str = "up"  # "up" | "down" | "right" | "left" | "none"
    beats: float = 4.0


@dataclass
class AcademyLesson:
    id: str
    chapter: int
    chapter_title: str
    title: str
    subtitle: str
    theory_intro: str
    mozzi_intro: str
    bpm: int
    steps: List[AcademyStep]
    is_song: bool = False


def _chord_step(
    root_pc: int, is_minor: bool, label: str, shape_idx: int, arrow_dir: str, hint: str
) -> AcademyStep:
    return AcademyStep(
        kind="chord",
        label=label,
        instruction=hint,
        root_pc=root_pc,
        is_minor=is_minor,
        shape_idx=shape_idx,
        arrow_dir=arrow_dir,
    )


ACADEMY_LESSONS: List[AcademyLesson] = [
    # ==================== CHAPTER 1: GESTOS DO ZERO ====================
    AcademyLesson(
        id="ch1_l1",
        chapter=1,
        chapter_title="CAP. 1 // PRIMEIROS GESTOS",
        title="Do, Re e Mi",
        subtitle="1, 2 e 3 dedos para cima",
        theory_intro="Mao direita apontando para cima: 1 dedo faz Do (C), 2 fazem Re (D) e 3 fazem Mi (E).",
        mozzi_intro="Comecando do zero: levante 1 dedo para cima para tocar Do Maior.",
        bpm=88,
        steps=[
            _chord_step(0, False, "C", 1, "up", "1 dedo (Indicador) p/ cima"),
            _chord_step(2, False, "D", 2, "up", "2 dedos (Ind + Med) p/ cima"),
            _chord_step(4, False, "E", 3, "up", "3 dedos abertos p/ cima"),
            _chord_step(0, False, "C", 1, "up", "Volte p/ Do (1 dedo p/ cima)"),
        ],
    ),
    AcademyLesson(
        id="ch1_l2",
        chapter=1,
        chapter_title="CAP. 1 // PRIMEIROS GESTOS",
        title="Completando as 7 Notas",
        subtitle="Fa (F), Sol (G), La (A) e Si (B)",
        theory_intro="4 dedos fazem Fa, mao aberta faz Sol, hang-loose faz La e so o polegar faz Si.",
        mozzi_intro="Preste atencao no polegar: dobrado no Fa e aberto no Sol.",
        bpm=88,
        steps=[
            _chord_step(5, False, "F", 4, "up", "4 dedos (polegar dobrado) p/ cima"),
            _chord_step(7, False, "G", 5, "up", "5 dedos bem abertos p/ cima"),
            _chord_step(9, False, "A", 6, "up", "Hang-loose (Pol + Min) p/ cima"),
            _chord_step(11, False, "B", 7, "up", "Apenas polegar p/ cima"),
        ],
    ),
    AcademyLesson(
        id="ch1_l3",
        chapter=1,
        chapter_title="CAP. 1 // PRIMEIROS GESTOS",
        title="Pausas com Punho",
        subtitle="Alternando acordes e silencio",
        theory_intro="Fechar a mao direita em punho corta o som na hora para dar ritmo entre os acordes.",
        mozzi_intro="Toque o acorde e feche a mao em punho para cortar o som no tempo certo.",
        bpm=90,
        steps=[
            _chord_step(0, False, "C", 1, "up", "Do Maior: 1 dedo p/ cima"),
            AcademyStep(kind="fist", label="PUNHO", instruction="Feche a mao em Punho (silencio)", shape_idx=0, arrow_dir="none"),
            _chord_step(7, False, "G", 5, "up", "Sol Maior: 5 dedos abertos"),
            AcademyStep(kind="fist", label="PUNHO", instruction="Feche em Punho novamente", shape_idx=0, arrow_dir="none"),
            _chord_step(0, False, "C", 1, "up", "Finalize em Do Maior (1 dedo)"),
        ],
    ),

    # ==================== CHAPTER 2: TEORIA SENTIDA ====================
    AcademyLesson(
        id="ch2_l1",
        chapter=2,
        chapter_title="CAP. 2 // MAIOR, MENOR E ACIDENTES",
        title="Maior vs. Menor",
        subtitle="Cima = Maior, Baixo = Menor",
        theory_intro="Mudar apenas uma nota do acorde altera o clima: mao para cima toca Maior e para baixo toca Menor.",
        mozzi_intro="Faca o gesto de La para cima e depois vire para baixo para ouvir a diferenca.",
        bpm=86,
        steps=[
            _chord_step(9, False, "A", 6, "up", "La MAIOR: Hang-loose p/ CIMA"),
            _chord_step(9, True, "Am", 6, "down", "La MENOR: vire p/ BAIXO e ouca!"),
            _chord_step(2, False, "D", 2, "up", "Re MAIOR: 2 dedos p/ CIMA"),
            _chord_step(2, True, "Dm", 2, "down", "Re MENOR: 2 dedos p/ BAIXO"),
            _chord_step(4, False, "E", 3, "up", "Mi MAIOR: 3 dedos p/ CIMA"),
            _chord_step(4, True, "Em", 3, "down", "Mi MENOR: 3 dedos p/ BAIXO"),
        ],
    ),
    AcademyLesson(
        id="ch2_l2",
        chapter=2,
        chapter_title="CAP. 2 // MAIOR, MENOR E ACIDENTES",
        title="Sustenido (#) e Bemol (b)",
        subtitle="Semitons na horizontal",
        theory_intro="Girar a mao para a direita sobe meio tom (#) e para a esquerda desce meio tom (b).",
        mozzi_intro="Vamos pegar as teclas pretas: direita sobe (#), esquerda desce (b).",
        bpm=86,
        steps=[
            _chord_step(5, False, "F", 4, "up", "Fa natural: 4 dedos p/ CIMA"),
            _chord_step(6, False, "F#", 4, "right", "Fa Sustenido: gire p/ DIREITA"),
            _chord_step(11, False, "B", 7, "up", "Si natural: polegar p/ CIMA"),
            _chord_step(10, False, "Bb", 7, "left", "Si Bemol: polegar p/ ESQUERDA"),
        ],
    ),

    # ==================== CHAPTER 3: EXPRESSAO & RITMO ====================
    AcademyLesson(
        id="ch3_l1",
        chapter=3,
        chapter_title="CAP. 3 // MAO ESQUERDA",
        title="Filtro de Brilho (Cutoff)",
        subtitle="Abrir e fechar a mao esquerda",
        theory_intro="Fechar a mao esquerda deixa o som mais fechado; abrir libera os agudos do sintetizador.",
        mozzi_intro="Feche a mao esquerda para abafar o timbre e abra devagar para dar brilho.",
        bpm=92,
        steps=[
            AcademyStep(kind="cutoff_low", label="FECHAR", instruction="Feche a mao ESQUERDA (Cutoff < 32%)", shape_idx=0, arrow_dir="none"),
            AcademyStep(kind="cutoff_high", label="ABRIR", instruction="Abra bem a mao ESQUERDA (Cutoff > 75%)", shape_idx=5, arrow_dir="none"),
            AcademyStep(kind="cutoff_low", label="FECHAR", instruction="Feche a mao ESQUERDA novamente", shape_idx=0, arrow_dir="none"),
            AcademyStep(kind="cutoff_high", label="ABRIR", instruction="Abra tudo para abrir o filtro!", shape_idx=5, arrow_dir="none"),
        ],
    ),
    AcademyLesson(
        id="ch3_l2",
        chapter=3,
        chapter_title="CAP. 3 // MAO ESQUERDA",
        title="Controlando o BPM",
        subtitle="Pulsos no ar com a mao esquerda",
        theory_intro="Pulsos para baixo com a mao esquerda ajustam o andamento (BPM) em tempo real.",
        mozzi_intro="Marque 4 pulsos firmes para baixo com a mao esquerda no seu ritmo.",
        bpm=96,
        steps=[
            AcademyStep(kind="pulse", label="PULSO 1", instruction="Mao ESQUERDA: pulso firme p/ baixo (1/4)", shape_idx=5, arrow_dir="down"),
            AcademyStep(kind="pulse", label="PULSO 2", instruction="Mao ESQUERDA: pulso firme p/ baixo (2/4)", shape_idx=5, arrow_dir="down"),
            AcademyStep(kind="pulse", label="PULSO 3", instruction="Mao ESQUERDA: pulso firme p/ baixo (3/4)", shape_idx=5, arrow_dir="down"),
            AcademyStep(kind="pulse", label="PULSO 4", instruction="Mao ESQUERDA: ultimo pulso (4/4)!", shape_idx=5, arrow_dir="down"),
        ],
    ),

    # ==================== CHAPTER 4: PALCO & MUSICAS ====================
    AcademyLesson(
        id="song_pop",
        chapter=4,
        chapter_title="CAP. 4 // MUSICAS",
        title="Classico Pop (I - V - vi - IV)",
        subtitle="C -> G -> Am -> F (2 voltas)",
        theory_intro="Base usada em centenas de musicas pop. Toque duas voltas seguidas mantendo o tempo.",
        mozzi_intro="Sequencia C, G, Am, F em duas voltas. Foque nas trocas limpas para buscar Rank S.",
        bpm=92,
        is_song=True,
        steps=[
            _chord_step(0, False, "C", 1, "up", "1 dedo p/ cima"),
            _chord_step(7, False, "G", 5, "up", "5 dedos abertos p/ cima"),
            _chord_step(9, True, "Am", 6, "down", "Hang-loose p/ baixo"),
            _chord_step(5, False, "F", 4, "up", "4 dedos (sem polegar) p/ cima"),
            _chord_step(0, False, "C", 1, "up", "Volta 2: 1 dedo p/ cima"),
            _chord_step(7, False, "G", 5, "up", "5 dedos abertos p/ cima"),
            _chord_step(9, True, "Am", 6, "down", "Hang-loose p/ baixo"),
            _chord_step(5, False, "F", 4, "up", "Finalize em Fa (4 dedos)"),
        ],
    ),
    AcademyLesson(
        id="song_groove",
        chapter=4,
        chapter_title="CAP. 4 // MUSICAS",
        title="Groove Menor (vi - IV - I - V)",
        subtitle="Am -> F -> C -> G (2 voltas)",
        theory_intro="Os mesmos acordes de Do Maior, mas comecando no Am para dar um clima mais dramatico.",
        mozzi_intro="Comece no La Menor (hang-loose para baixo) e siga a sequencia sem pressa.",
        bpm=96,
        is_song=True,
        steps=[
            _chord_step(9, True, "Am", 6, "down", "Hang-loose p/ baixo"),
            _chord_step(5, False, "F", 4, "up", "4 dedos (sem polegar) p/ cima"),
            _chord_step(0, False, "C", 1, "up", "1 dedo p/ cima"),
            _chord_step(7, False, "G", 5, "up", "5 dedos abertos p/ cima"),
            _chord_step(9, True, "Am", 6, "down", "Volta 2: Hang-loose p/ baixo"),
            _chord_step(5, False, "F", 4, "up", "4 dedos p/ cima"),
            _chord_step(0, False, "C", 1, "up", "1 dedo p/ cima"),
            _chord_step(7, False, "G", 5, "up", "Feche em Sol (5 dedos)"),
        ],
    ),
    AcademyLesson(
        id="song_jazz",
        chapter=4,
        chapter_title="CAP. 4 // MUSICAS",
        title="Cafe Jazz (ii - V - I - vi)",
        subtitle="Dm -> G -> C -> Am",
        theory_intro="Cadencia classica do Jazz e da Bossa Nova: o Dm prepara o G, que resolve no C.",
        mozzi_intro="Sinta o movimento de Dm para G e depois para C. Troque com calma.",
        bpm=88,
        is_song=True,
        steps=[
            _chord_step(2, True, "Dm", 2, "down", "2 dedos p/ baixo"),
            _chord_step(7, False, "G", 5, "up", "5 dedos abertos p/ cima"),
            _chord_step(0, False, "C", 1, "up", "1 dedo p/ cima"),
            _chord_step(9, True, "Am", 6, "down", "Hang-loose p/ baixo"),
            _chord_step(2, True, "Dm", 2, "down", "Volta 2: 2 dedos p/ baixo"),
            _chord_step(7, False, "G", 5, "up", "5 dedos abertos p/ cima"),
            _chord_step(0, False, "C", 1, "up", "1 dedo p/ cima"),
            _chord_step(9, True, "Am", 6, "down", "Feche em Am"),
        ],
    ),
    AcademyLesson(
        id="song_epic",
        chapter=4,
        chapter_title="CAP. 4 // MUSICAS",
        title="Progressao em Fa (F - Bb - Gm - C)",
        subtitle="Com Bemol (Bb) e acorde Menor",
        theory_intro="Em Fa Maior o Si vira Si Bemol (Bb). Mistura acordes Maiores, Menor e Bemol.",
        mozzi_intro="Atencao no Bb (polegar para a esquerda) e no Gm (5 dedos para baixo).",
        bpm=90,
        is_song=True,
        steps=[
            _chord_step(5, False, "F", 4, "up", "4 dedos p/ cima"),
            _chord_step(10, False, "Bb", 7, "left", "Polegar p/ ESQUERDA"),
            _chord_step(7, True, "Gm", 5, "down", "5 dedos p/ BAIXO"),
            _chord_step(0, False, "C", 1, "up", "1 dedo p/ cima"),
            _chord_step(5, False, "F", 4, "up", "Volta 2: 4 dedos p/ cima"),
            _chord_step(10, False, "Bb", 7, "left", "Polegar p/ ESQUERDA"),
            _chord_step(7, True, "Gm", 5, "down", "5 dedos p/ BAIXO"),
            _chord_step(0, False, "C", 1, "up", "Feche em Do Maior"),
        ],
    ),
]

LESSON_BY_ID: Dict[str, AcademyLesson] = {l.id: l for l in ACADEMY_LESSONS}


class MozziAcademySession:
    """
    Motor de sessao da Academia + Coach Inteligente Offline (Mozzi).
    Gerencia licoes de gestos, teoria, expressao (cutoff/pulso) e musicas completas,
    emitindo diagnosticos especificos de erro e resumo final para XP/Rank/Ranking.
    """

    def __init__(self, celebration_duration: float = 0.95):
        self.active: bool = False
        self.lesson: AcademyLesson = ACADEMY_LESSONS[0]
        self.step_idx: int = 0
        self.phase: str = "WAITING"  # "WAITING" | "CELEBRATING" | "COMPLETED"
        self.celebration_duration = float(celebration_duration)
        self.celebrate_started_at = 0.0
        self.celebrate_until = 0.0
        self.celebrated_step: Optional[AcademyStep] = None

        self.score: int = 0
        self.correct_steps: int = 0
        self.total_attempts: int = 0
        self.streak: int = 0
        self.max_streak: int = 0
        self.hit_minor: bool = False
        self.hit_accidental: bool = False
        self.transition_errors: Dict[Tuple[str, str], int] = {}
        self.last_label: str = "Inicio"
        self.last_step_time: float = 0.0

        self.mozzi_mood: str = "idle"
        self.mozzi_line: str = "Escolha uma licao na Academia ou toque livre no palco."
        self.feedback_type: str = "info"

        self._wrong_key: Optional[Tuple] = None
        self._wrong_since: float = 0.0
        self._last_penalized_key: Optional[Tuple] = None
        self.completion_seq: int = 0

    def start_lesson(self, lesson_id: str, now: Optional[float] = None):
        if now is None:
            now = time.monotonic()
        lesson = LESSON_BY_ID.get(lesson_id, ACADEMY_LESSONS[0])
        self.lesson = lesson
        self.active = True
        self.step_idx = 0
        self.phase = "WAITING"
        self.celebrated_step = None
        self.score = 0
        self.correct_steps = 0
        self.total_attempts = 0
        self.streak = 0
        self.max_streak = 0
        self.hit_minor = False
        self.hit_accidental = False
        self.transition_errors = {}
        self.last_label = "Inicio"
        self.last_step_time = now
        self._wrong_key = None
        self._last_penalized_key = None
        self.mozzi_mood = "conducting" if lesson.is_song else "coaching"
        self.mozzi_line = lesson.mozzi_intro
        self.feedback_type = "info"

    def start_next_lesson(self, now: Optional[float] = None):
        ids = [l.id for l in ACADEMY_LESSONS]
        try:
            cur = ids.index(self.lesson.id)
            nxt = ids[(cur + 1) % len(ids)]
        except ValueError:
            nxt = ids[0]
        self.start_lesson(nxt, now=now)

    def stop(self):
        self.active = False
        self.phase = "WAITING"
        self.celebrated_step = None
        self._wrong_key = None
        self._last_penalized_key = None
        self.mozzi_mood = "idle"
        self.mozzi_line = "Palco livre. Toque acordes ou grave um loop."
        self.feedback_type = "info"

    def get_expected_step(self) -> Optional[AcademyStep]:
        if not self.active or self.phase == "COMPLETED" or self.step_idx >= len(self.lesson.steps):
            return None
        return self.lesson.steps[self.step_idx]

    def get_display_step(self) -> Optional[AcademyStep]:
        if self.phase == "CELEBRATING" and self.celebrated_step is not None:
            return self.celebrated_step
        return self.get_expected_step()

    def get_accuracy(self) -> int:
        if self.total_attempts <= 0:
            return 100
        return int(round((self.correct_steps / self.total_attempts) * 100.0))

    def celebration_progress(self, now: Optional[float] = None) -> float:
        if self.phase != "CELEBRATING" or self.celebration_duration <= 0.0:
            return 0.0
        if now is None:
            now = time.monotonic()
        return max(0.0, min(1.0, (now - self.celebrate_started_at) / self.celebration_duration))

    def tick(self, now: Optional[float] = None) -> bool:
        if not self.active or self.phase != "CELEBRATING":
            return False
        if now is None:
            now = time.monotonic()
        if now >= self.celebrate_until:
            self.step_idx += 1
            self.celebrated_step = None
            self._wrong_key = None
            self._last_penalized_key = None
            self.last_step_time = now

            if self.step_idx >= len(self.lesson.steps):
                self.phase = "COMPLETED"
                self.completion_seq += 1
                acc = self.get_accuracy()
                if acc >= 80:
                    self.mozzi_mood = "proud"
                elif acc >= 60:
                    self.mozzi_mood = "happy"
                else:
                    self.mozzi_mood = "sad"
                self.mozzi_line = (
                    f"Licao '{self.lesson.title}' concluida com {acc}% de precisao e {self.score} pontos."
                )
                self.feedback_type = "success"
                return True

            self.phase = "WAITING"
            nxt = self.get_expected_step()
            if self.streak >= 3:
                self.mozzi_mood = "excited"
            elif self.lesson.is_song:
                self.mozzi_mood = "conducting"
            else:
                self.mozzi_mood = "coaching"
            if nxt is not None:
                self.mozzi_line = f"Proximo: {nxt.label} ({nxt.instruction})"
            self.feedback_type = "info"
            return True
        return False

    def _succeed_step(self, step: AcademyStep, now: float):
        elapsed = max(0.1, now - self.last_step_time)
        ideal_sec = (60.0 / max(40.0, float(self.lesson.bpm))) * step.beats
        timing_err = abs(elapsed - ideal_sec) / max(0.5, ideal_sec)

        self.total_attempts += 1
        self.correct_steps += 1
        self.streak += 1
        self.max_streak = max(self.max_streak, self.streak)

        if step.kind == "chord":
            if step.is_minor:
                self.hit_minor = True
            if step.arrow_dir in ("right", "left"):
                self.hit_accidental = True

        bonus = 150 if timing_err <= 0.40 else 110
        self.score += bonus + self.streak * 25
        self.last_label = step.label

        self.phase = "CELEBRATING"
        self.celebrated_step = step
        self.celebrate_started_at = now
        self.celebrate_until = now + self.celebration_duration
        self.feedback_type = "success"

        if self.streak >= 4:
            self.mozzi_mood = "excited"
            self.mozzi_line = f"{self.streak} seguidos sem erro. {step.label} certinho."
        elif step.kind == "chord" and step.is_minor:
            self.mozzi_mood = "happy"
            self.mozzi_line = f"{step.label} entrou limpo. Reparou como o Menor muda o clima?"
        elif step.kind == "chord" and step.arrow_dir in ("right", "left"):
            self.mozzi_mood = "happy"
            self.mozzi_line = f"Boa, {step.label} no tempo certo."
        elif step.kind == "fist":
            self.mozzi_mood = "happy"
            self.mozzi_line = "Pausa limpa no punho."
        elif step.kind in ("cutoff_low", "cutoff_high"):
            self.mozzi_mood = "vibing"
            self.mozzi_line = (
                "Som fechado e suave."
                if step.kind == "cutoff_low"
                else "Filtro aberto, som com mais brilho."
            )
        elif step.kind == "pulse":
            self.mozzi_mood = "excited"
            self.mozzi_line = f"{step.label} marcado no tempo."
        else:
            self.mozzi_mood = "happy"
            self.mozzi_line = f"{step.label} certinho."

    def observe(
        self,
        chord_det: Optional[ChordDetection],
        left_cutoff: Optional[float],
        left_pulsed: bool,
        now: Optional[float] = None,
    ):
        if now is None:
            now = time.monotonic()
        self.tick(now)
        if not self.active or self.phase != "WAITING":
            return

        target = self.get_expected_step()
        if target is None:
            return

        # 1. Left-hand expression & pulse lessons
        if target.kind == "cutoff_low":
            if left_cutoff is not None and left_cutoff <= 0.32:
                self._succeed_step(target, now)
            return
        if target.kind == "cutoff_high":
            if left_cutoff is not None and left_cutoff >= 0.75:
                self._succeed_step(target, now)
            return
        if target.kind == "pulse":
            if left_pulsed:
                self._succeed_step(target, now)
            return

        # 2. Fist silence lesson
        if target.kind == "fist":
            if chord_det is not None and chord_det.shape_idx == 0:
                self._succeed_step(target, now)
            return

        # 3. Chord gesture lessons & songs
        if chord_det is None or chord_det.root_pc is None:
            self._wrong_key = None
            self._last_penalized_key = None
            return

        det_key = (chord_det.root_pc, chord_det.is_minor)
        if det_key == (target.root_pc, target.is_minor):
            self._wrong_key = None
            self._last_penalized_key = None
            self._succeed_step(target, now)
            return

        # Debounce transitions for 0.38s before coaching a mistake
        if det_key != self._wrong_key:
            self._wrong_key = det_key
            self._wrong_since = now
            return

        if (now - self._wrong_since) >= 0.38 and det_key != self._last_penalized_key:
            self._last_penalized_key = det_key
            self.total_attempts += 1
            self.streak = 0
            tr_key = (self.last_label, target.label)
            self.transition_errors[tr_key] = self.transition_errors.get(tr_key, 0) + 1
            self.feedback_type = "warning"
            mood, line = self._diagnose_chord_mistake(chord_det, target, tr_key)
            self.mozzi_mood = mood
            self.mozzi_line = line

    def _diagnose_chord_mistake(
        self, det: ChordDetection, target: AcademyStep, tr_key: Tuple[str, str]
    ) -> Tuple[str, str]:
        """Smart offline musical coach: pinpoints orientation vs finger-shape vs transition mistakes."""
        dir_pt = {
            "up": "pra CIMA (Maior)",
            "down": "pra BAIXO (Menor)",
            "right": "pra DIREITA (Sustenido #)",
            "left": "pra ESQUERDA (Bemol b)",
        }

        # Case A: Exact right hand shape, ONLY orientation is wrong!
        if det.shape_idx == target.shape_idx and det.orientation != target.arrow_dir:
            return (
                "coaching",
                f"Dedos certos, mas tocou {det.short_label}. Vire a mao {dir_pt.get(target.arrow_dir, '')} para fazer {target.label}.",
            )

        # Case B: Repeated struggle on the same chord transition -> empathetic sad Mozzi!
        if self.transition_errors.get(tr_key, 0) >= 2:
            return (
                "sad",
                f"Essa troca {tr_key[0]} para {tr_key[1]} enroscou. Faca sem pressa: {target.instruction}.",
            )

        # Case C: Common beginner confusion Fa (4 fingers) vs Sol (5 fingers)
        if target.shape_idx == 4 and det.shape_idx == 5:
            return (
                "coaching",
                "Isso foi Sol (5 dedos). Para tocar Fa, esconda o polegar na palma.",
            )
        if target.shape_idx == 5 and det.shape_idx == 4:
            return (
                "coaching",
                "Faltou abrir o polegar junto com os outros dedos para fazer Sol.",
            )

        # Case D: Generic friendly correction -> curious thinking Mozzi!
        return (
            "thinking",
            f"Saiu {det.short_label}, mas o proximo e {target.label} ({target.instruction}).",
        )

    def to_telemetry(self, now: float) -> dict:
        disp = self.get_display_step()
        return {
            "active": bool(self.active),
            "lesson_id": self.lesson.id,
            "chapter": int(self.lesson.chapter),
            "lesson_title": self.lesson.title,
            "theory_intro": self.lesson.theory_intro,
            "is_song": bool(self.lesson.is_song),
            "phase": self.phase,
            "current_step": int(min(self.step_idx, max(0, len(self.lesson.steps) - 1))),
            "total_steps": int(len(self.lesson.steps)),
            "steps": [st.label for st in self.lesson.steps],
            "display_step": (
                {
                    "kind": disp.kind,
                    "cifra": disp.label,
                    "shape_idx": int(disp.shape_idx),
                    "shape_hint": disp.instruction,
                    "arrow_dir": disp.arrow_dir,
                }
                if disp is not None
                else None
            ),
            "score": int(self.score),
            "accuracy": int(self.get_accuracy()),
            "streak": int(self.streak),
            "max_streak": int(self.max_streak),
            "chords_hit": int(self.correct_steps),
            "hit_minor": bool(self.hit_minor),
            "hit_accidental": bool(self.hit_accidental),
            "mozzi_mood": self.mozzi_mood,
            "feedback_message": self.mozzi_line,
            "feedback_type": self.feedback_type,
            "celebration_progress": round(float(self.celebration_progress(now)), 3),
            "completion_seq": int(self.completion_seq),
        }
