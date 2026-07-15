# 2D Heat Diffusion

## Demo

![Four-frame heat diffusion montage showing injected heat spreading over time](assets/demo.png)

Frames show the same simulation at t=0, 25%, 50%, and 100% after injecting heat into the plate.

A real-time solver for the **2D heat equation** on a steel plate, rendered with [`macroquad`](https://github.com/not-fl3/macroquad).

It uses an explicit finite-difference scheme to propagate temperature across a grid and visualizes the field with a black-body-style colormap, so you can watch heat conduct, diffuse, and equilibrate live.

## The math

The heat equation in two dimensions:

\[
\frac{\partial u}{\partial t} = \kappa \nabla^2 u = \kappa \left( \frac{\partial^2 u}{\partial x^2} + \frac{\partial^2 u}{\partial y^2} \right)
\]

Discretized with forward Euler in time and central differences in space:

\[
u_{i,j}^{t+1} = u_{i,j}^{t} + \alpha \left( u_{i+1,j} + u_{i-1,j} + u_{i,j+1} + u_{i,j-1} - 4 u_{i,j} \right), \quad \alpha = \frac{\kappa \, \Delta t}{\Delta x^2}
\]

where \(\kappa\) is the thermal diffusivity of steel (\(\approx 1.18 \times 10^{-5}\,\text{m}^2/\text{s}\)).

## Run it

```bash
cargo run --release
```

Click/drag to inject heat sources and watch them spread.

## Stability and limits

The solver uses an explicit finite-difference step with \(\alpha = 0.059\), below the 2D stability limit of \(0.25\). It is fast enough for the fixed 200x100 demo grid, but it is not an adaptive, implicit, or physically calibrated solver.

License: MIT.
