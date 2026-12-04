# C05-02 — Quantitative local dynamics and the integer bridge

New elementary deductions about the historically correct F(z)=(2+7z-(2+5z)cos(pi z))/4. No novelty, formal proof assistant verification or external literature survey claimed.

## Explicit attracting disks

F'(z)=[7-5cos(pi z)+pi(2+5z)sin(pi z)]/4.
F''(z)=[10pi sin(pi z)+pi^2(2+5z)cos(pi z)]/4.
For |z|<=4.001 and |Im z|<=0.001, |sin(pi z)| and |cos(pi z)| <= cosh(pi*0.001)<1.001 (power series and pi<22/7). Hence |F''| <= (10pi+pi^2(2+5*4.001))*1.001/4 <70. All disks below are contained in that region. Along a line segment from center c, |F'(z)-F'(c)| <=70|z-c|.

Write D(c,r) for closed complex disk. F(0)=0, F'(0)=1/2. On D(0,1/10000) derivative modulus <=0.507<0.51; F maps it strictly inside itself and contracts, giving certified attraction to0.

For the integer cycle define D1=D(1,0.0001), D4=D(4,0.00031), D2=D(2,0.000165). At integer centers F'(1)=3, F'(4)=F'(2)=1/2. On these disks derivative modulus bounded respectively by 3.1, 0.53, 0.53 (via the bound70). Thus:
- F(D1) contained in D4, since 3.1*0.0001=0.00031.
- F(D4) contained in D2, since 0.53*0.00031=0.0001643<0.000165.
- F(D2) contained in D1, since 0.53*0.000165=0.00008745<0.0001.

F^3 maps D1 to itself with Lipschitz factor <=3.1*0.53^2=0.87079<1; the same cyclic bound holds for the other disks. Therefore entry into any disk implies convergence to the cycle with phase-specific iterates. These are exact analytic bounds with deliberately conservative rational radii, not numerical estimates of actual basin size. The multiplier exactly 3/4 agrees with attraction. Strict positivity for positive real inputs follows from the convex blend. In particular small positive real inputs in D0 converge to0, not the integer cycle.

## Infinite real fixed-point obstruction

Set h(x)=F(x)-x. For every positive integer k, h(2k)=-k<0, h(2k+1)=4k+3>0, h(2k+2)=-(k+1)<0. Continuity guarantees at least one noninteger fixed point in each interval (2k,2k+1) and (2k+1,2k+2); the latter argument also holds for k=0. In (0,1), h is negative sufficiently near0 by F'(0)=1/2 and positive at1, so there is a fixed point there as well. Therefore there are infinitely many positive real fixed points other than0 and the 3-cycle. Any universal positive-real convergence to either of those two attractors is false.

At any positive real fixed point x, cos(pi x)=(2+3x)/(2+5x), with |sin(pi x)|=sqrt(8x+16x^2)/(2+5x). Substituting into F' gives

    F'(x)=1-1/(2+5x) +/- (pi/4)sqrt(8x+16x^2),

plus on (2k,2k+1), minus on (2k+1,2k+2). All such fixed points in rising intervals with k>=1 are repelling (x>2, plus term exceeds 1/(2+5x)); those in falling intervals with k>=0 are repelling (x>1, minus term >2). This is a local multiplier conclusion, not a uniqueness statement or full classification of fixed points in C. No numerical root finder used.

## Nonuniqueness of analytic interpolation

For any entire h, F_h=F+sin(pi z)h(z) is an entire interpolation of exactly the same integer values. For h=1/pi, F_h'(even)=3/2, F_h'(odd)=2. Thus the integer cycle is unchanged but its multiplier becomes 2*(3/2)^2=9/2, repelling, and0 becomes repelling. Off-integer local attraction is not necessary for the discrete conjecture to be true and cannot by itself imply it. Even specifying all integer derivatives does not uniquely fix an entire extension: use sin^2(pi z)h(z). No uniqueness theorem based on an accumulation point applies to the integer lattice in C.

## Precise bridge and evaluated obstruction

Let B be the basin defined by dist(F^j(z),{1,4,2})->0 as j->infinity; alternatively use union of all finite preimages of D1,D4,D2 (these are equivalent because the disks are attracting, and convergence in distance implies eventual entry into the union). For n a positive integer, F^j(n)=T^j(n) is always a positive integer. If n in B, eventual distance <1/2 implies an exact cycle member, hence reaches1. Conversely any n reaching1 belongs to B. No positive integer lies in basin0: distance to0 always >=1. Thus N_{>0} subset B is exactly the conjecture, not a relaxed real/complex analogue. Equivalently every positive integer lies in the union of finite preimages of the three explicit disks.

The local disks and fixed-point obstruction evaluate a tempting strategy: prove all positive reals converge to the cycle (false); prove all positive reals converge to one of the two known attractors (also false). Excluding the zero basin for integers is insufficient: the other possible orbit types are not ruled out, including escaping orbits, other integer cycles and any nonconverging bounded dynamics in the ambient complex plane. For integer orbits boundedness forces eventual periodicity, so boundedness plus exclusion of other positive integer cycles would suffice; neither follows from local attraction. The exact global integer basin inclusion remains open.

## Next

One bounded complex diagnostic is useful as a negative-control illustration of competing behaviors, not a proof of basin coverage. Before executing, predeclare grid, capped iteration/overflow threshold, conservative disk-entry tests, exact controls and ambiguous outcomes. Use pinned isolated Rust implementation. No symbolic expansion above depth3; quantitative proof uses the derivative chain rule only. No new numerical grid or root search performed here.

## Literature cross-check and general integer-cycle multiplier

See [literature cross-check](literature-crosscheck.md) for dated historical evidence, older published interpolation, the November 2026 preprint and the adapted proof that every hypothetical positive integer cycle is attracting for F. The fundamental multiplier and integer derivative calculations overlap published work; do not claim novelty. This strengthens the obstruction to using local attraction alone as a global proof.
