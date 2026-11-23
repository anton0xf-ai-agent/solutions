Set Universe Polymorphism.

Lemma bug (A B: Type) (H: A = B) (x: A) (y: B)
  (E: eq_rect A (fun T => T) x B H = y) : True.
Proof. subst B. exact I. Qed.
(* Anomaly "File "kernel/constant_typing.ml", line 302, characters 7-13: Assertion failed." *)
