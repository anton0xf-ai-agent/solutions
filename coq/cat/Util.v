Require Import PropExtensionality ProofIrrelevanceFacts Description JMeq.

Module PI.
  Definition proof_irrelevance := PropExtensionality.proof_irrelevance.
End PI.

Module Export PIFacts := ProofIrrelevanceTheory PI.

Notation " x ~= y " := (@JMeq _ x _ y) (at level 70, no associativity).

Definition cast {A B: Type} (H: A = B) (a: A): B.
  subst B. exact a.
Defined.

Theorem cast_refl {A: Type} (H: A = A) (a: A): cast H a = a.
Proof.
  assert (Heq: H = eq_refl). { apply proof_irrelevance. }
  rewrite Heq. simpl. reflexivity.
Qed.

Definition uninhabit_unique {X: Type}
  (H: inhabited X)
  (Hu: forall x y: X, x = y)
  : X.
  pose (P := fun _: X => True). apply proj1_sig with P.
  apply constructive_definite_description.
  destruct H as [x]. exists x.  split.
  - exact I.
  - intros y _. apply Hu.
Defined.
