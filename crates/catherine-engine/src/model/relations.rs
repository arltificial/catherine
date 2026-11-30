//! keys (the mono side, format 1.3), coproducts (the colimit side,
//! format 1.5), and pullbacks (the limit side, format 1.6). Split out of
//! `model.rs` so the model module stays inside the repo's file-size gate.
//!
//! Responsibilities: define [`Key`], [`Coproduct`], and [`Pullback`] and
//! their canonical sort keys (`(object, arrows, status)` for keys and
//! coproducts, `(apex, legs, cospan, status)` for pullbacks). All three
//! are parsed-and-validated shapes: the parser guarantees declared,
//! duplicate-free arrows with the relation's own typing (non-empty for
//! keys; exactly two legs and two cospan arrows for pullbacks), so the
//! types carry no validity re-check.
//!
//! Rationale: one declaration grammar means one canonicalization path —
//! sharing the module keeps the `sort_key` implementations and their
//! status rule visibly identical.

use super::{ConstraintStatus, Ident};

/// A declared row order (format 1.8, openspec change
/// `add-declared-object-orders`): a preorder on `object`'s rows induced
/// by a family of subobject predicates
/// `x ≤ y  ⟺  ∀ i. Pᵢ(x) ⟹ Pᵢ(y)` (design Decision 1), beside the
/// endomorphism `closure` whose closure laws (idempotence as an ordinary
/// equation; extensiveness and monotonicity over the declared family)
/// `check` executes. Each predicate is an arrow-agreement subobject: a
/// non-empty, duplicate-free list of declared arrows sourced at `object`
/// and sharing a target; `P(x)` holds exactly when all the member's
/// cells at `x` are resolved and equal. The parser guarantees every
/// list's shape, so the type carries no validity re-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// The object the preorder ranges over.
    pub object: Ident,
    /// The endomorphism whose closure laws are executed over the order.
    pub closure: Ident,
    /// The predicate family, each member in declared arrow order (the
    /// family's index is the predicate's identity).
    pub predicates: Vec<Vec<Ident>>,
    /// Accepted orders are executed constraints; proposed ones are
    /// questions (the equation, key, coproduct, and pullback status
    /// rule, verbatim).
    pub status: ConstraintStatus,
    /// The declared Galois connection `f ⊣ g` to an ordered peer
    /// (additive 1.9); absent in every pre-connection document and
    /// omitted from canonical bytes when `None` (hash-neutral).
    pub connection: Option<Connection>,
}

/// A declared Galois connection (format 1.9, openspec change
/// `add-declared-object-orders` tasks 3.1-3.2): `f ⊣ g` between the
/// declaring order's object and an ordered peer — `f: A→B`, `g: B→A` —
/// whose implications `f(a) ≤_B b ⟺ a ≤_A g(b)` `check` executes one
/// implication at a time, each with its own witness (design Decision 4).
/// The parser guarantees both arrows declared and correctly typed and
/// that the peer carries its own order entry, so the type carries no
/// validity re-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// The peer object `B` the connection runs to (its own
    /// `schema.orders` entry supplies `≤_B`).
    pub peer: Ident,
    /// The left adjoint `f: A→B`.
    pub f: Ident,
    /// The right adjoint `g: B→A`.
    pub g: Ident,
}

/// The borrowed `Order` fields the canonical sort key reads: object,
/// closure, predicate families, the optional connection triple, status.
pub type OrderSortKey<'a> = (
    &'a Ident,
    &'a Ident,
    &'a Vec<Vec<Ident>>,
    Option<(&'a Ident, &'a Ident, &'a Ident)>,
    &'static str,
);

impl Order {
    /// The canonical sort key —
    /// `(object, closure, predicates, connection, status)`. Order list
    /// position in the input file is presentation (design
    /// Decision 4): the parser stores orders sorted by this key and the
    /// serializer emits them in the same order defensively.
    pub fn sort_key(&self) -> OrderSortKey<'_> {
        (
            &self.object,
            &self.closure,
            &self.predicates,
            self.connection.as_ref().map(|c| (&c.peer, &c.f, &c.g)),
            self.status.as_str(),
        )
    }
}

/// A declarative key: injectivity of an object's arrow-value tuple over
/// that object's rows (format 1.3, `add-declarative-keys`). The arrows
/// are generating morphisms sourced at `object`; the parser guarantees
/// non-empty, duplicate-free, declared, and source-typed, so the type
/// carries no validity re-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// The object the injectivity claim ranges over.
    pub object: Ident,
    /// The key's arrows, in the declared order (the tuple's slots).
    pub arrows: Vec<Ident>,
    /// Accepted keys are executed constraints; proposed keys are
    /// questions (the equation status rule, verbatim).
    pub status: ConstraintStatus,
}

impl Key {
    /// The canonical sort key — `(object, arrows, status)`. Key list
    /// order in the input file is presentation (design Decision 4): the
    /// parser stores keys sorted by this key and the serializer emits
    /// them in the same order defensively.
    pub fn sort_key(&self) -> (&Ident, &Vec<Ident>, &'static str) {
        (&self.object, &self.arrows, self.status.as_str())
    }
}

/// A declared coproduct (format 1.5, openspec change
/// `add-coproduct-exhaustiveness`): the variant set of `object` over the
/// injection arrows `V_k → object`. The declaration asserts coverage
/// (every row of `object` lies in some injection's image) and
/// disjointness (no row lies in two images). The arrows are declared
/// generating morphisms targeted at `object`; the parser guarantees the
/// list non-empty, duplicate-free, declared, and injective-shaped, so
/// the type carries no validity re-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coproduct {
    /// The object the coverage and disjointness claims range over.
    pub object: Ident,
    /// The injection arrows, in the declared order.
    pub arrows: Vec<Ident>,
    /// Accepted coproducts are executed constraints; proposed ones are
    /// questions (the equation and key status rule, verbatim).
    pub status: ConstraintStatus,
}

impl Coproduct {
    /// The canonical sort key — `(object, arrows, status)`. Coproduct
    /// list order in the input file is presentation (design Decision 4):
    /// the parser stores coproducts sorted by this key and the serializer
    /// emits them in the same order defensively.
    pub fn sort_key(&self) -> (&Ident, &Vec<Ident>, &'static str) {
        (&self.object, &self.arrows, self.status.as_str())
    }
}

/// A declared pullback square (format 1.6, openspec change
/// `add-pullback-checks`): the apex `P` over the legs `p1, p2: P → A, B`
/// and the cospan `f: A → C`, `g: B → C` with `tgt f = tgt g`. The
/// declaration asserts the pullback universal property over the instance
/// (commutes, covers, unique). The parser guarantees the apex is a
/// declared object, both legs and both cospan arrows are declared, the
/// legs source at the apex, the cospan arrows share a target, and no
/// arrow name repeats across the four positions, so the type carries no
/// validity re-check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pullback {
    /// The square's apex object.
    pub apex: Ident,
    /// The legs, in declared order (`p1, p2`), each sourced at `apex`.
    pub legs: Vec<Ident>,
    /// The cospan arrows, in declared order (`f, g`), sharing a target.
    pub cospan: Vec<Ident>,
    /// Accepted pullbacks are executed constraints; proposed ones are
    /// questions (the equation, key, and coproduct status rule, verbatim).
    pub status: ConstraintStatus,
}

impl Pullback {
    /// The canonical sort key — `(apex, legs, cospan, status)`. Pullback
    /// list order in the input file is presentation (design Decision 4):
    /// the parser stores pullbacks sorted by this key and the serializer
    /// emits them in the same order defensively.
    pub fn sort_key(&self) -> (&Ident, &Vec<Ident>, &Vec<Ident>, &'static str) {
        (&self.apex, &self.legs, &self.cospan, self.status.as_str())
    }
}
