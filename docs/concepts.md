# Concepts and ownership

Valanga owns dependency-free game and evaluation protocols.

Structural protocols describe compatible interfaces; they do not prove game
rules, checkpoint contents or mathematical correctness. Separate acting roles
(two-player Color versus single-player SoloRole), outcomes, score certainty and
state modifications. Domain packages supply dynamics/codecs; search consumers
supply tree storage, backup and policy.
