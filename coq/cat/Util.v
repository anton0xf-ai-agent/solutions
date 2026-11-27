Require Import PropExtensionality ProofIrrelevanceFacts Epsilon.

Module PI.
  Definition proof_irrelevance := PropExtensionality.proof_irrelevance.
End PI.

Module Export PIFacts := ProofIrrelevanceTheory PI.

Definition cast {A B: Type} (H: A = B) (a: A): B.
  subst B. exact a.
Defined.

Theorem cast_refl {A: Type} (H: A = A) (a: A): cast H a = a.
Proof.
  assert (Heq: H = eq_refl). { apply proof_irrelevance. }
  rewrite Heq. simpl. reflexivity.
Qed.

Definition uninhabit {X: Type} (H: inhabited X): X := epsilon H (fun _ => True).
