Require Import Basics Setoid Equality JMeq.
Require Import FunctionalExtensionality PropExtensionality ProofIrrelevance.
From ACat Require Import Cat Functor CatC Util.
  
Open Scope cat_scope.

Record preorder :=
  mk_preorder {
      X: Type;
      le: X -> X -> Prop where "x <= y" := (le x y);
      le_refl x: x <= x;
      le_trans x y z: x <= y -> y <= z -> x <= z;
    }.

Arguments le {p}.
Arguments le_refl {p}.
Arguments le_trans {p} {x y z}.

Declare Scope order_scope.
Delimit Scope order_scope with order.
Bind Scope order_scope with preorder.
Notation "x <= y" := (le x y): order_scope.
Open Scope order_scope.

Theorem preorder_ext {a b: preorder} (HX: a.(X) = b.(X))
  (Hle: forall x y: a.(X), x <= y <-> cast HX x <= cast HX y)
  : a = b.
Proof.
  destruct a as [aX ale a_refl a_trans], b as [bX ble b_refl b_trans].
  simpl in *. subst bX.
  assert (ale = ble).
  { apply functional_extensionality. intro x.
    apply functional_extensionality. intro y. simpl in Hle.
    apply propositional_extensionality. apply Hle. }
  subst ble. f_equal; apply proof_irrelevance.
Qed.

Definition preorder_as_cat (p: preorder): cat.
  refine {|
      ob := p.(X);
      hom x y := x <= y;
      id := le_refl;
      comp (x y z: p.(X)) (f: y <= z) (g: x <= y) := le_trans g f;
    |}; intros; apply proof_irrelevance.
Defined.

Theorem preorder_is_thin (p: preorder): thin (preorder_as_cat p).
Proof.
  unfold thin. intros. simpl in *. apply proof_irrelevance.
Qed.

Definition cat_to_preorder (C: cat): preorder.
  refine {|
      X := C.(ob);
      le x y := inhabited (x ~> y);
    |}.
  - (* le_refl *) intros. apply inhabits. apply C.(id).
  - (* le_trans *) intros x y z Hxy Hyz.
    destruct Hxy as [f], Hyz as [g].
    apply inhabits. apply (comp g f).
Defined.

(* https://ncatlab.org/nlab/show/preorder#preorder_reflection *)
Definition preorder_reflection (C: cat): functor C (preorder_as_cat (cat_to_preorder C)).
  refine {|
      map_ob (x: C.(ob)) := x : (preorder_as_cat (cat_to_preorder C)).(ob);
      map_hom (x y: C.(ob)) (f: x ~> y) := inhabits f;
    |}; intros; reflexivity.
Defined.

Definition preorder_reflection_inv (C: cat) (H: thin C)
  : functor (preorder_as_cat (cat_to_preorder C)) C.
  unfold thin in H.
  unshelve refine {|
               map_ob (x: (preorder_as_cat (cat_to_preorder C)).(ob)) := x : C.(ob);
             |}.
  { (* map_hom *) simpl. intros x y f. exact (uninhabit f). }
  all: simpl; intros; apply H.
Defined.

Theorem thin_is_preorder (C: cat) (Hth: thin C):
  C ≅[catc] preorder_as_cat (cat_to_preorder C).
Proof.
  unfold thin in Hth.
  exists (preorder_reflection C), (preorder_reflection_inv C Hth).
  unfold inversion, inverse. simpl. split; apply functor_ext; intros; simpl.
  - reflexivity.
  - rewrite (Hth x y _ f). reflexivity.
  - reflexivity.
  - simpl in *. rewrite (proof_irrelevance _ _ f). reflexivity.
Qed.

Record preorder_hom (dom cod: preorder) :=
  mk_preorder_hom {
    map: dom.(X) -> cod.(X);
    respect_le (x y: dom.(X)): x <= y -> map x <= map y;
  }.

Arguments map {dom cod}.
Arguments respect_le {dom cod}.

Definition preorder_hom_id (p: preorder): preorder_hom p p.
  refine {| map := Datatypes.id |}.
  intros x y H. unfold Datatypes.id. exact H.
Defined.

Definition preorder_hom_comp {a b c: preorder}
  (f: preorder_hom b c) (g: preorder_hom a b): preorder_hom a c.
  refine {| map := compose f.(map) g.(map) |}.
  intros x y H. unfold compose.
  apply f.(respect_le), g.(respect_le). exact H.
Defined.

Theorem preorder_hom_ext {a b: preorder} (f g: preorder_hom a b):
  f.(map) = g.(map) -> f = g.
Proof.
  intro H. destruct f as [f fr], g as [g gr]. simpl in H.
  subst g. f_equal. apply proof_irrelevance.
Qed.

Definition cat_preorder: cat.
  refine {|
      ob := preorder;
      hom := preorder_hom;
      id := preorder_hom_id;
      comp := @preorder_hom_comp;
    |}; intros; apply preorder_hom_ext; reflexivity.
Defined.

Definition preorder_hom_as_functor {a b: preorder} (f: preorder_hom a b)
  : functor (preorder_as_cat a) (preorder_as_cat b).
  refine {|
      map_ob (x: ob (preorder_as_cat a)) := f.(map) x : ob (preorder_as_cat b);
      map_hom (x y: ob (preorder_as_cat a)) (H: x <= y) :=
        f.(respect_le) x y H;
    |}; intros; simpl; apply proof_irrelevance.
Defined.

Definition preorder_embedding: functor cat_preorder catc.
  refine {|
      map_ob (x: cat_preorder.(ob)) := preorder_as_cat x : catc.(ob);
      map_hom := @preorder_hom_as_functor;
    |}; intros; simpl; apply functor_ext; reflexivity.
Defined.

(* TODO simplify *)
Theorem preorder_embedding_correct: embedding preorder_embedding.
Proof.
  split.
  - intros a b H. simpl in H.
    destruct a as [aX ale a_refl a_trans], b as [bX ble b_refl b_trans].
    inversion H as [[HX Hhom]]. subst bX.
    apply inj_pair2 in Hhom.
    assert (ale = ble) as Hle.
    { apply functional_extensionality. intro x.
      apply functional_extensionality. intro y.
      apply (f_equal (fun f => f x y)) in Hhom.
      apply propositional_extensionality.
      split; intro Hxy; [exact (cast Hhom Hxy) | exact (cast (eq_sym Hhom) Hxy)]. }
    subst ble. f_equal; apply proof_irrelevance.
  - intros a b f g H. simpl in H. apply preorder_hom_ext.
    inversion H as [Hmap]. exact Hmap.
Qed.
