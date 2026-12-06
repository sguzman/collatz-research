# R01 — Start-index survival architecture

Definitions follow C06, standard uncompressed T(n)=n/2 if even and 3n+1 if odd; stop at first 1. A(1)=1; A(n)=T(n) otherwise. tau(1)=0; tau(n)=infinity permitted. B_t(n)=1_{tau(n)>t}. G_t(z)=sum_{n>=1} B_t(n)z^n, |z|<1. B_t(1)=0 and B_{t+1}(n)=B_t(T(n)) for n>=2. G_0=z²/(1-z); 0<=B_{t+1}<=B_t<=1. Absolute, locally uniform convergence by geometric majorant; dominated convergence gives analytic G_inf and convergence uniform on compact subdisks. For each real 0<r<1, G_inf(r)=0 iff all starts hit 1; failing m implies G_inf(r)>=r^m. Tail after degree N bounded by |z|^(N+1)/(1-|z|). C06 already established the analogous full-support weighted survival criterion; no novelty claimed.

## Candidate exact recurrence (informal derivation; independent audit R02)
Even n=2m gives sum B_t(m)z^(2m)=G_t(z²). Odd n>=3 written n=2k+1, k>=1, gives T(n)=6k+4. Thus
G_{t+1}(z)=G_t(z²)+sum_{k>=1} B_t(6k+4) z^(2k+1).
No parity independence, no n=1 term. Define P_{6,4}F(w)=sum_{m≡4 mod6} [w^m]F(w) w^m = (1/6)sum_{j=0}^5 omega^(-4j) F(omega^j w), omega=exp(2pi i/6). With z=w³,
G_{t+1}(w³)=G_t(w^6)+w^(-1) P_{6,4}G_t(w)-B_t(4)w³.
The apparent singularity at w=0 is removable. All exponents multiples of 3, so no root branch issue. B_t(4)=1 for t=0,1 and 0 for t>=2. Limit satisfies same homogeneous equation without correction. This is the uncompressed first-hit analogue of known Berg–Meinardus coefficient operators for the reduced map; exact comparison deferred.

## Complementary polynomial
H_t(z)=z/(1-z)-G_t(z)=sum_{tau(n)<=t}z^n. Predecessors of y are 2y and (y-1)/3 if latter is odd >=3; 1 stays absorbed. Maximum nontrivial predecessor <=2y. Induction from root 1 gives all reached starts <=2^t, and the power 2^t has exact hitting time t. Hence H_t is finite polynomial of exact degree 2^t, H_0=z; supports nested. No need to enumerate all starts to derive this; actual support may still grow. A lower bound for survival is G_t(r)>=r^(2^(t+1)) because that power has not hit. This lower bound tends to zero and is not an upper estimate.

## Candidate obstruction (audit R03)
For arbitrary nonnegative analytic coefficient vectors with coefficient zero at 1, define killed backward pullback L via the exact even/odd predecessor rule. For F(z)=z^m with m≡4 mod6 and m>=10, LF=z^(2m)+z^((m-1)/3). At fixed r in (0,1), LF(r)/F(r)>=r^(-(2m+1)/3), unbounded as m tends to infinity along this class. Thus no finite uniform one-step bound in the weighted coefficient l1 norm sum |a_m|r^m on the entire finitely supported domain, let alone universal contraction there. This is not a statement about the restricted survival orbit or all other weights/spaces. It explains why one cannot simply integrate/evaluate the recurrence and assume geometric contraction. C06's unweighted operator obstruction is related but distinct. Need independently audited proof and targeted alternatives.

## Literature orientation (2026-12-06)
- Berg and Meinardus, Functional equations connected with the Collatz problem (Results Math. 25, 1–12, 1994; bibliographic source https://portal.mardi4nfdi.de/wiki/Functional_equations_connected_with_the_Collatz_problem, abstract/search metadata inspected). Reduced-map iterated generating functions and linear root-of-unity functional equations already known. Portal date metadata differs from commonly cited 1994; confirm primary bibliography before asserting exact date.
- Berg and Meinardus, The 3n+1 Collatz Problem and Functional Equations (1995), https://www.math.uni-rostock.de/math/pub/romako/heft48/berg2.html, bibliographic page/search excerpt; full text not inspected.
- Neklyudov, Functional analysis approach to the Collatz conjecture, https://arxiv.org/abs/2106.11859 (2021 preprint; abstract inspected); adjoint Berg–Meinardus operator has dilation and third-root filter. Published version reported as Results Math. 79 (2024), article 140, DOI 10.1007/s00025-024-02167-7; secondary metadata inspected, not full proof. Theorems on stopping-time transforms and fixed-point equivalences are closely relevant, not yet fully compared.
- Lagarias annotated bibliography https://arxiv.org/abs/math/0309224, search excerpts document earlier holomorphic fixed-point equivalence. C06 prior source audit remains applicable.
No independent novelty claim. R02 should inspect accessible relevant text and distinguish reduced/uncompressed and absorbing/nonabsorbing conventions. No PDFs analyzed in this orientation; abstracts and indexed excerpts only.
