Part III builds the engine: one program that multiplies in *every* geometric algebra, for
any number of dimensions and any signature. It rests on two small ideas. A product of
basis vectors is a pattern of bits, and an algebra is a type. Around them grow a generic
`Multivector`, a family of products obtained by filtering a single loop, and tests that
check the laws of the algebra exactly, with whole numbers, in six algebras at once.

This is the part with the most Rust in it: traits with associated types and constants,
zero-sized types, a declarative macro, operator overloading for generic types. The
geometry of Parts I and II does not disappear: its hand-written types are the reference
that the engine is tested against.
