import Init

/-!
# First departure from a relation on states

A deterministic machine replies once per input. The relation R can, for
example, pair states that agree after deleting a field about a spent
client. No finiteness, fairness or scheduling assumptions are needed.
All lengths count inputs. Each experiment compares two start states on
the same list of inputs.
-/
namespace Exposure

structure Machine (S I O : Type) where
  reply : S → I → O
  next : S → I → S

variable {S I O : Type} (m : Machine S I O) (R : S → S → Prop)

def trace (s : S) : List I → List O
  | [] => []
  | a :: w => m.reply s a :: trace (m.next s a) w

/-- A common input path preserving both equal replies and R, including
the starting and ending pairs. -/
inductive Inside : S → S → List I → S → S → Prop where
  | nil {s t} : R s t → Inside s t [] s t
  | cons {s t a p u v} : R s t → m.reply s a = m.reply t a →
      Inside (m.next s a) (m.next t a) p u v → Inside s t (a :: p) u v

/-- A different reply now, or equal replies followed by a departure
from R whose successors the remaining inputs distinguish. -/
def Departure (u v : S) (a : I) (q : List I) : Prop :=
  m.reply u a ≠ m.reply v a ∨
  (m.reply u a = m.reply v a ∧ ¬ R (m.next u a) (m.next v a) ∧
    trace m (m.next u a) q ≠ trace m (m.next v a) q)

variable {s t u v : S} {a : I} {p q : List I} {n : Nat}

theorem join (path : Inside m R s t p u v) (exit : Departure m R u v a q) :
    trace m s (p ++ a :: q) ≠ trace m t (p ++ a :: q) := by
  induction path with
  | nil _ =>
    intro eq
    have e := List.cons.inj eq
    exact exit.elim (fun bad => bad e.1) (fun later => later.2.2 e.2)
  | cons _ _ _ ih =>
    intro eq
    exact ih exit (List.cons.inj eq).2

/-- The decomposition preserves the entire distinguishing word. -/
theorem first_departure (start : R s t) (w : List I) :
    trace m s w ≠ trace m t w ↔
    ∃ p a q u v, w = p ++ a :: q ∧ Inside m R s t p u v ∧ Departure m R u v a q := by
  constructor
  · intro diff
    induction w generalizing s t with
    | nil => exact False.elim (diff rfl)
    | cons a w ih =>
      by_cases eq : m.reply s a = m.reply t a
      · have tail : trace m (m.next s a) w ≠ trace m (m.next t a) w := by
          intro same
          apply diff
          rw [trace, trace, eq, same]
        by_cases rel : R (m.next s a) (m.next t a)
        · obtain ⟨p, b, q, u, v, rfl, path, exit⟩ := ih rel tail
          exact ⟨a :: p, b, q, u, v, rfl, .cons start eq path, exit⟩
        · exact ⟨[], a, w, s, t, rfl, .nil start, .inr ⟨eq, rel, tail⟩⟩
      · exact ⟨[], a, w, s, t, rfl, .nil start, .inl eq⟩
  · rintro ⟨p, a, q, u, v, rfl, path, exit⟩
    exact join m R path exit

def Minimum (P : Nat → Prop) (n : Nat) : Prop :=
  P n ∧ ∀ k, P k → n ≤ k

private theorem minimum_le (P : Nat → Prop) (k : Nat) (hk : P k) :
    ∃ n, Minimum P n ∧ n ≤ k := by
  induction k using Nat.strongInductionOn with
  | ind k ih =>
    by_cases smaller : ∃ j, j < k ∧ P j
    · obtain ⟨j, lt, hj⟩ := smaller
      obtain ⟨n, best, le⟩ := ih j lt hj
      exact ⟨n, best, Nat.le_trans le (Nat.le_of_lt lt)⟩
    · exact ⟨k, ⟨hk, fun j hj => Nat.le_of_not_lt (fun lt => smaller ⟨j, lt, hj⟩)⟩,
        Nat.le_refl k⟩

def SeparatesAt (s t : S) (n : Nat) : Prop :=
  ∃ w, trace m s w ≠ trace m t w ∧ w.length = n

/-- An immediate distinction costs one input beyond the path. A silent
departure adds the shortest distinguishing length of the successor pair.
Equivalent successors generate no candidate. -/
def Candidate (s t : S) (n : Nat) : Prop :=
  ∃ p u v a, Inside m R s t p u v ∧
    ((m.reply u a ≠ m.reply v a ∧ n = p.length + 1) ∨
      (m.reply u a = m.reply v a ∧ ¬ R (m.next u a) (m.next v a) ∧
        ∃ k, Minimum (SeparatesAt m (m.next u a) (m.next v a)) k ∧ n = p.length + 1 + k))

theorem candidate_sound (cost : Candidate m R s t n) : SeparatesAt m s t n := by
  obtain ⟨p, u, v, a, path, exit⟩ := cost
  rcases exit with ⟨diff, rfl⟩ | ⟨eq, outside, k, best, rfl⟩
  · exact ⟨p ++ [a], join m R path (.inl diff), List.length_append p [a]⟩
  · obtain ⟨q, diff, rfl⟩ := best.1
    refine ⟨p ++ a :: q, join m R path (.inr ⟨eq, outside, diff⟩), ?_⟩
    rw [List.length_append, List.length_cons, Nat.succ_eq_add_one,
      Nat.add_comm q.length 1, Nat.add_assoc]

theorem candidate_le (start : R s t) (sep : SeparatesAt m s t n) :
    ∃ k, Candidate m R s t k ∧ k ≤ n := by
  obtain ⟨w, diff, rfl⟩ := sep
  obtain ⟨p, a, q, u, v, rfl, path, exit⟩ := (first_departure m R start w).mp diff
  rw [List.length_append, List.length_cons, Nat.succ_eq_add_one,
    Nat.add_comm q.length 1, ← Nat.add_assoc]
  rcases exit with now | ⟨eq, outside, later⟩
  · exact ⟨_, ⟨p, u, v, a, path, .inl ⟨now, rfl⟩⟩, Nat.le_add_right _ _⟩
  · obtain ⟨k, best, le⟩ := minimum_le (SeparatesAt m (m.next u a) (m.next v a))
      q.length ⟨q, later, rfl⟩
    exact ⟨_, ⟨p, u, v, a, path, .inr ⟨eq, outside, k, best, rfl⟩⟩,
      Nat.add_le_add_left le _⟩

/-- Exact shortest length, including the case in which neither minimum exists. -/
theorem shortest_iff (start : R s t) (n : Nat) :
    Minimum (SeparatesAt m s t) n ↔ Minimum (Candidate m R s t) n := by
  constructor
  · rintro ⟨sep, best⟩
    obtain ⟨k, cost, le⟩ := candidate_le m R start sep
    have eq := Nat.le_antisymm le (best k (candidate_sound m R cost))
    exact ⟨eq ▸ cost, fun j cand => best j (candidate_sound m R cand)⟩
  · rintro ⟨cost, best⟩
    refine ⟨candidate_sound m R cost, ?_⟩
    intro j sep
    obtain ⟨k, cand, le⟩ := candidate_le m R start sep
    exact Nat.le_trans (best k cand) le

/-- A pair may be identified exactly when no observable departure is reachable. -/
theorem erasable_iff (start : R s t) :
    (∀ w, trace m s w = trace m t w) ↔ ¬ ∃ n, Candidate m R s t n := by
  constructor
  · rintro same ⟨n, cost⟩
    obtain ⟨w, diff, _⟩ := candidate_sound m R cost
    exact diff (same w)
  · intro none w
    apply Classical.byContradiction
    intro diff
    obtain ⟨k, cand, _⟩ := candidate_le m R start (n := w.length) ⟨w, diff, rfl⟩
    exact none ⟨k, cand⟩

end Exposure
