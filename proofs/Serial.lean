import Init

/-!
# Exact completion tickets require unbounded information

Only the response to a single completion probe is constrained. Each history
must leave the corresponding ticket live. It suffices to accept the live
serial and reject every older one. Future ticket probes are unnecessary.
Every persistent fact used to answer is included in the transducer state.
One client with at most one outstanding operation suffices.

This file uses Lean core alone.
-/
namespace Serial

/-- Deterministic total transition-output machine. -/
structure Machine (S I O : Type) where
  first : S
  step : S → I → O × S

variable {S I O : Type}

def run (m : Machine S I O) (s : S) : List I → S
  | [] => s
  | x :: xs => run m (m.step s x).2 xs

def trace (m : Machine S I O) (s : S) : List I → List O
  | [] => []
  | x :: xs => (m.step s x).1 :: trace m (m.step s x).2 xs

def reached (m : Machine S I O) (history : List I) : S :=
  run m m.first history

/-- Equal internal states after two histories yield the same future responses. -/
theorem equal_future (m : Machine S I O) (a b continuation : List I)
    (same : reached m a = reached m b) :
    trace m (reached m a) continuation = trace m (reached m b) continuation := by
  rw [same]

/-- Finite pigeonhole argument, with no library cardinality assumptions.
Remove the first input and reuse its vacated output for the last output slot. -/
theorem pigeonhole (n : Nat) (f : Fin (n + 1) → Fin n)
    (inj : ∀ a b, f a = f b → a = b) : False := by
  induction n with
  | zero => exact Fin.elim0 (f 0)
  | succ n ih =>
    have avoid (i : Fin (n + 1)) : (f i.succ).val ≠ (f 0).val :=
      fun eq => i.succ_ne_zero (inj i.succ 0 (Fin.ext eq))
    have small (x : Fin (n + 1)) (h : x.val ≠ n) : x.val < n :=
      Nat.lt_of_le_of_ne (Nat.le_of_lt_succ x.isLt) h
    let g (i : Fin (n + 1)) : Fin n :=
      ⟨if (f i.succ).val = n then (f 0).val else (f i.succ).val, by
        by_cases h : (f i.succ).val = n
        · rw [if_pos h]
          exact small (f 0) (fun eq => avoid i (h.trans eq.symm))
        · rw [if_neg h]
          exact small (f i.succ) h⟩
    apply ih g
    intro i j eq
    apply Fin.succ_inj.mp
    apply inj
    apply Fin.ext
    have e := congrArg Fin.val eq
    change (if (f i.succ).val = n then (f 0).val else (f i.succ).val) =
      (if (f j.succ).val = n then (f 0).val else (f j.succ).val) at e
    by_cases hi : (f i.succ).val = n <;> by_cases hj : (f j.succ).val = n
    · exact hi.trans hj.symm
    · rw [if_pos hi, if_neg hj] at e
      exact False.elim (avoid j e.symm)
    · rw [if_neg hi, if_pos hj] at e
      exact False.elim (avoid i e)
    · rw [if_neg hi, if_neg hj] at e
      exact e

/-- Input serials are one-based. History index i has the live ticket i+1. -/
structure Probes (I O : Type) where
  history : Nat → List I
  complete : Nat → I
  accepts : O → Prop

def reply (m : Machine S I O) (p : Probes I O) (j i : Nat) : O :=
  (m.step (reached m (p.history j)) (p.complete (i + 1))).1

/-- Check only the current and stale tickets among the first count alternatives. -/
def ChecksThrough (m : Machine S I O) (p : Probes I O) (count : Nat) : Prop :=
  ∀ i j, i ≤ j → j < count → (p.accepts (reply m p j i) ↔ i = j)

def ChecksPast (m : Machine S I O) (p : Probes I O) : Prop :=
  ∀ i j, i ≤ j → (p.accepts (reply m p j i) ↔ i = j)

def Exact (m : Machine S I O) (p : Probes I O) : Prop :=
  ∀ i j, p.accepts (reply m p j i) ↔ i = j

/-- Use the earlier of the two tickets. No comparison of issue outputs is needed. -/
theorem live_injective (m : Machine S I O) (p : Probes I O)
    (count : Nat) (ok : ChecksThrough m p count) (i j : Nat)
    (hi : i < count) (hj : j < count)
    (same : reached m (p.history i) = reached m (p.history j)) : i = j := by
  have ordered (a b : Nat) (ab : a ≤ b) (hb : b < count)
      (eq : reached m (p.history a) = reached m (p.history b)) : a = b := by
    apply (ok a b ab hb).mp
    unfold reply
    rw [← eq]
    exact (ok a a (Nat.le_refl a) (Nat.lt_of_le_of_lt ab hb)).mpr rfl
  exact (Nat.le_total i j).elim
    (fun ij => ordered i j ij hj same)
    (fun ji => (ordered j i ji hi same.symm).symm)

/-- With no serial limit the reachable state map is injective on the naturals. -/
theorem unbounded_injective (m : Machine S I O) (p : Probes I O)
    (ok : ChecksPast m p) (i j : Nat)
    (same : reached m (p.history i) = reached m (p.history j)) : i = j := by
  have finite : ChecksThrough m p (i + j + 1) := fun a b ab _ => ok a b ab
  exact live_injective m p _ finite i j
    (Nat.lt_succ_of_le (Nat.le_add_right i j))
    (Nat.lt_succ_of_le (Nat.le_add_left j i)) same

/-- It is enough for state labels to be faithful on the selected histories.
The machine itself may have additional unreachable states. -/
def Faithful (m : Machine S I O) (p : Probes I O) (n : Nat) (label : S → Fin n) : Prop :=
  ∀ i j, label (reached m (p.history i)) = label (reached m (p.history j)) →
    reached m (p.history i) = reached m (p.history j)

theorem finite_lower_bound (m : Machine S I O) (p : Probes I O)
    (count : Nat) (ok : ChecksThrough m p count)
    (n : Nat) (label : S → Fin n) (faithful : Faithful m p n label) :
    count ≤ n := by
  apply Nat.le_of_not_gt
  intro gt
  let f (i : Fin (n + 1)) := label (reached m (p.history i.val))
  apply pigeonhole n f
  intro i j eq
  apply Fin.ext
  exact live_injective m p count ok i.val j.val
    (Nat.lt_of_le_of_lt (Nat.le_of_lt_succ i.isLt) gt)
    (Nat.lt_of_le_of_lt (Nat.le_of_lt_succ j.isLt) gt)
    (faithful i.val j.val eq)

/-- No finite labeling of the observable state suffices for arbitrarily many
live ticket alternatives, even with at most one ticket live at a time. -/
theorem no_finite_labels (m : Machine S I O) (p : Probes I O)
    (ok : ChecksPast m p) (n : Nat) (label : S → Fin n)
    (faithful : Faithful m p n label) : False := by
  have finite : ChecksThrough m p (n + 1) := fun a b ab _ => ok a b ab
  have impossible := finite_lower_bound m p (n + 1) finite n label faithful
  exact Nat.not_succ_le_self n impossible

theorem no_finite_stale_checker (n : Nat) (m : Machine (Fin n) I O) (p : Probes I O) :
    ¬ ChecksPast m p := fun ok => no_finite_labels m p ok n id (fun _ _ eq => eq)

/-- A fortiori, exact response on all probes requires infinitely many states. -/
theorem no_finite_machine (n : Nat) (m : Machine (Fin n) I O) (p : Probes I O) :
    ¬ Exact m p := by
  intro ok
  exact no_finite_stale_checker n m p (fun i j _ => ok i j)

/- A concrete one-client machine realizes the hypotheses. It stores a
natural issue count and a busy bit. Release requires exact equality, and
even the issue response reveals only success or failure. -/
namespace Example

inductive Command where
  | issue
  | complete (serial : Nat)

def counter : Machine (Nat × Bool) Command Bool where
  first := (0, false)
  step s c := match c with
    | .issue => if s.2 then (false, s) else (true, (s.1 + 1, true))
    | .complete k =>
        if s.2 then
          if s.1 = k then (true, (s.1, false)) else (false, s)
        else (false, s)

def live : Nat → List Command
  | 0 => [.issue]
  | i + 1 => live i ++ [.complete (i + 1), .issue]

def probes : Probes Command Bool where
  history := live
  complete := .complete
  accepts := fun ok => ok = true

theorem run_append (m : Machine S I O) (s : S) (xs ys : List I) :
    run m s (xs ++ ys) = run m (run m s xs) ys := by
  induction xs generalizing s with
  | nil => rfl
  | cons x _ ih => exact ih (m.step s x).2

theorem live_state (i : Nat) : reached counter (live i) = (i + 1, true) := by
  induction i with
  | zero => rfl
  | succ i ih =>
    unfold reached at *
    rw [live, run_append, ih]
    change run counter (if i + 1 = i + 1 then
      (true, (i + 1, false)) else (false, (i + 1, true))).2 [.issue] = _
    rw [if_pos rfl]
    rfl

theorem realizes_exact : Exact counter probes := by
  intro i j
  unfold reply
  change (counter.step (reached counter (live j)) (.complete (i + 1))).1 = true ↔ _
  rw [live_state]
  change (if j + 1 = i + 1 then (true, (j + 1, false))
    else (false, (j + 1, true))).1 = true ↔ _
  constructor
  · intro accepted
    by_cases eq : j + 1 = i + 1
    · exact (Nat.succ.inj eq).symm
    · rw [if_neg eq] at accepted
      contradiction
  · intro eq
    rw [eq, if_pos rfl]

end Example

end Serial
