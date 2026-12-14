# 2048 for GamePKG

GamePKG adaptation of Adrien Ball’s 2048-rs.
Upstream: https://github.com/adrienball/2048-rs
Revision: 9e972c43e51b153f66b31a08c37eee140a0d2e57

Sliding preserves the upstream rule of merging each tile once per move. The
portable model stores tile exponents in individual bytes so 32768 tiles can
merge into 65536 and beyond without the old nibble representation overflowing.
The original MIT row implementation remains as a regression reference; tests
compare every row below its representation limit in both directions.
The full upstream license is included in assets/LICENSE-2048.txt.

Spawning uses fresh host-provided randomness, uniform selection among empty
cells and the pinned command-line application's 10% probability of a four.
Its initial two occupies the first row's second cell, followed by a random tile.
The graphical UI, merge scoring, best score, 2048 win/continue and game-over
states, restart, and 128-step undo are GamePKG integration features. The board,
score, best, continue flag and undo history persist in the game's scoped save.
Unknown or damaged saves are preserved until the player explicitly starts anew.
Host history reports scores up to its u32 limit; the board UI and save retain u64
scores. Exponents are bounded at 63 for checked integer arithmetic.

Controls: arrows/WASD move, Z/controller B undoes, Enter/Start begins a new game,
and C/controller A continues after winning. Held input does not repeat moves.
A restart keeps the best score. Undo restores the previous board and score;
it keeps the best score and does not consume random values.

X/controller Y asks the original expectimax solver for one move; V/controller X
toggles autoplay. Undo/new-game input stops autoplay and cancels pending work.
Manual moves cancel the current search. Autoplay waits at the win prompt until
C/continue is pressed, and starts disabled on each launch, as in the original.

The solver retains the original CLI's combined evaluator (monotonicity power 4,
empty-space weight 200, alignment weight 500), adaptive depth starting at 3,
0.1 four probability, 0.001 branch cutoff and last-direction tie handling.
Search proceeds cooperatively across frames; it does not abandon unfinished
branches or substitute a shallower/greedy decision. The memo table is limited to
32768 positions to respect game memory; when full, uncached branches still run.
Tiles beyond 32768 use the highest original adaptive-depth tier. No guest
crates, function pointers, trait objects, macros or threads are needed.

Reference fixtures come from the unchanged pinned upstream executable, not
from this port. Unit tests match its decisions/evaluations and compare chunk
sizes. One complete deterministic game reached 2048 after 932 turns with score
20676; this is a regression fixture, not a promise that every autoplay game wins.
Native, Wasm and Chromium tests cover actual assistance, autoplay stop, undo,
win/continue, cancellation and persistence.

No random crate, OS device or clock is exposed to the game. Building this
source requires the updated GamePKG source host with `gamepkg::random_u64()`;
previously published host binaries may lack that API. GamePKG's integration code
uses Apache-2.0 terms; original upstream code keeps its MIT notice.

Thumbnail artwork credits, source links, modifications and license terms are
included in NOTICE.

Native builds use the `game_main` entry and GamePKG-owned image, input, timing,
randomness and capability-file services. Save bytes and scoped `tick-save` names
are preserved. Save-discovery failures preserve existing data, and entropy
failures stop the frame before publishing a save or image.
