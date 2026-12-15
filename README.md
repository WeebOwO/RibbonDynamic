# RibbonDynamic

RibbonDynamic is a Rust prototype for authoring stylized ribbon motion. Edit two closed paths, one at the middle and one at the tip, and preview how the motion travels along a 3D bone chain. The default setup drives four bones with a circular middle path and a figure eight at the tip.

![Four bones driving a red ribbon with gold trim through one swing cycle](docs/media/motion.gif)

[Watch the full editor recording (MP4, 1180 × 700, 30 fps, 2 seconds)](docs/media/ribbon.mp4)

## Run the editor

Use a Rust toolchain that supports the 2024 edition. The desktop sample builds raylib through Cargo and needs a native C/C++ toolchain and CMake. Run these commands from the repository root.

~~~sh
cargo run --locked -p sample
cargo test --workspace --locked
~~~

![Raylib editor with the four-bone ribbon on the left and editable YZ paths, swing speed, wave count and amplitude on the right](docs/media/editor.png)

**Try this first.** Pause with **Space** and drag **Wave Count** from 0 to 1. The tip target stays in place while the middle target moves halfway around its path. Switch from four bones to eight with **=**. The phase at the midpoint stays the same, but the extra bones change how closely the ribbon follows the guides.

The right panel shows the middle path in teal and the tip path in gold. The pink dot tracks the actual tip after the bones have been posed. A gap between the gold and pink dots shows the effect of enforcing bone lengths.

| Control | Effect |
| --- | --- |
| **Middle** or **Tip**, then drag a white point | Edit that path in the YZ plane. Click its name again to finish. |
| **Backspace** | Restore the selected path to its default shape. |
| **Swing Speed** | Set path traversals per animation second. The default is 0.5 Hz. |
| **Wave Count** | Set the total phase lag from tip to root. The default is 0.6 cycles. |
| **Amplitude** | Scale both paths together. The default is 1×. |
| **G / T** | Decrease or increase twist about the bone axis. |
| **− / =** | Remove or add a bone, from 2 to 24. |
| **B / X** | Toggle the skeleton or the local coordinate axes. |
| **Space**, **← / →** | Pause or resume, or step by 1/30 of an animation second. |
| **↑ / ↓** | Change preview speed for both swing and twist. |
| **Right drag / middle drag** | Look around or pan. |
| **WASD**, **Q / E**, **Shift**, **wheel** | Fly, move down or up, boost, or adjust camera speed. |
| **R / Esc** | Reset the camera or close the editor. |

## How the motion is generated

### 1. Sample two paths by distance

Each path is a periodic Catmull–Rom spline through eight editable points. The editor maps horizontal motion to Z and vertical motion to Y. [Curve](crates/rdynamic/src/trajectory.rs) caches cumulative lengths over 256 straight segments and rebuilds the table after a point changes. A binary search maps each phase to a spline parameter, so uneven point spacing still gives approximately uniform travel along each path.

### 2. Propagate phase from the tip

For a chain of $N$ equal bones, joint $i$ has normalized bind position $u=i/N$, with the root at 0 and the tip at 1. The swing phase at that joint is

$$
\phi(u,t) = \bigl(\psi(t) - W(1-u)\bigr) \bmod 1.
$$

Here $W$ is **Wave Count** and $\psi$ is the accumulated tip phase in cycles. At a constant swing frequency $f$ and starting from zero, $\psi(t)=ft$. The editor actually advances the phase by $f\Delta t$ so changing the speed keeps the current position.

With $W=0.6$, the midpoint lags the tip by 0.3 cycles. At 0.5 Hz that is 0.6 seconds. The lag per bone is $W/N$, so changing the bone count preserves the phase at each shared bind position. Wave Count measures phase, which can differ from the number of visible crests on a figure-eight path.

### 3. Morph the trajectories

Let $M$ and $E$ be the middle and tip displacements in the YZ plane, embedded in 3D with zero X component. Both paths are sampled at the same local phase $\phi$. The root stays fixed.

$$
C(u,\phi) =
\begin{cases}
2u\,M(\phi) & 0 \le u \le 0.5 \\
(2-2u)\,M(\phi) + (2u-1)\,E(\phi) & 0.5 < u \le 1
\end{cases}
$$

The target position is

$$
P_{\mathrm{target}}(u,t) = (u,0,0) + A\,C(u,\phi(u,t)).
$$

**Amplitude** $A$ scales the displacement. The interpolation already tapers motion toward the root. Even when the bone count is odd, the middle path still defines the shape at $u=0.5$.

### 4. Convert guides to bone rotations

[Trajectory::sample](crates/rdynamic/src/trajectory.rs) aligns each bone's +X axis with the direction between adjacent targets, then applies twist around that axis. Twist advances independently at 0.5 Hz and grows toward the tip with $\sqrt{u}$. Set Swing Speed to zero to see the ribbon twist around a stationary centerline.

The sampler returns parent-relative quaternions, $q_{\mathrm{local}}=q_{\mathrm{parent}}^{-1}q_{\mathrm{world}}$. [Pose::from_local](crates/rdynamic/src/skin.rs) reconstructs the joints by forward kinematics, advancing exactly $1/N$ per bone. [Pose::vertex](crates/rdynamic/src/skin.rs) blends the two nearest bone transforms. The [renderer](crates/sample/src/render.rs) keeps the mesh at 24 longitudinal segments for every bone count.

## Capture and scope

~~~sh
cargo run --locked -p sample -- --snapshot
cargo run --locked -p sample -- --capture
~~~

The first command writes `target/ribbon-live.png`. The second writes 60 PNGs to `target/trajectory/` at a fixed 30 fps. The default swing and twist complete one cycle in those two seconds. Other frequencies may require a different loop duration.

The current editor uses a straight, unit-length bind chain. It previews procedural motion and keeps edits in memory for the session. Model import, animation asset export, collision handling and physical inertia are outside the current implementation.

## References

- Naoaki Kataoka, Tomokazu Ishikawa and Ichiro Matsuda. [A Method to Create Fluttering Hair Animations That Can Reproduce Animator’s Techniques](https://doi.org/10.1145/3355056.3364582). *SIGGRAPH Asia 2019 Posters*, 2019. Sections 3.1–3.2 motivate the two sketched paths and tip-led wave propagation. Equation (2) uses a delay per control-point interval. RibbonDynamic uses a total phase lag across the chain. The piecewise linear morph, arc-length sampling and 3D bone reconstruction are implementation choices here.
- Edwin Catmull and Raphael Rom. [A Class of Local Interpolating Splines](https://doi.org/10.1016/B978-0-12-079050-0.50020-5). *Computer Aided Geometric Design*, 1974, pp. 317–326. The editor uses the uniform Catmull–Rom formulation with cyclic point indexing.
