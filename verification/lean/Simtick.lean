import Init

namespace Simtick

def total : List Nat → Nat
  | [] => 0
  | w :: ws => w + total ws

/-- Each holding contributes at most one cap to the total weight. -/
theorem capped_total (cap : Nat) (weights : List Nat)
    (bounded : ∀ w ∈ weights, w ≤ cap) :
    total weights ≤ weights.length * cap := by
  induction weights with
  | nil => exact Nat.zero_le _
  | cons w ws ih =>
    have head := bounded w (List.Mem.head _)
    have tail := ih (fun x hx => bounded x (List.Mem.tail _ hx))
    have capacity : (w :: ws).length * cap = cap + ws.length * cap :=
      (Nat.succ_mul ws.length cap).trans (Nat.add_comm _ _)
    exact capacity.symm ▸ Nat.add_le_add head tail

/-- A shortfall in combined capacity rules out full investment. -/
theorem infeasible_cap (cap full : Nat) (weights : List Nat)
    (bounded : ∀ w ∈ weights, w ≤ cap)
    (shortfall : weights.length * cap < full) :
    total weights ≠ full :=
  Nat.ne_of_lt (Nat.lt_of_le_of_lt (capped_total cap weights bounded) shortfall)

/-- Clear the denominator of the pass-through fraction before accounting. -/
theorem split_charge (gross passed retained scale : Nat)
    (shares : passed + retained = scale) :
    gross * passed + gross * retained = gross * scale :=
  (Nat.mul_add gross passed retained).symm.trans (congrArg (gross * ·) shares)

/-- Shift extra units from the company's share to the customers' share. -/
theorem absorbed_cost (gross remaining extra : Nat) :
    gross * remaining ≤ gross * (remaining + extra) :=
  Nat.mul_le_mul_left gross (Nat.le_add_right remaining extra)

end Simtick

#print axioms Simtick.capped_total
#print axioms Simtick.infeasible_cap
#print axioms Simtick.split_charge
#print axioms Simtick.absorbed_cost
