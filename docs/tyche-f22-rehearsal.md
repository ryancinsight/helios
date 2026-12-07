# F22 Tyche stream v2 consumer handoff

Product baseline `cd9db33aeb3e2a71a82eb4694ac7cae193e2bbad`. The temporary Git rehearsal has been replaced by registry `tyche-core 0.6.0`, released source `976c85affbff0d66e8ade3184ca3d08e4eb31afa` and archive SHA-256 `481e5499c71b60c8255eda9de74309fbb247066e4534d7b89067bec25c011d8e`. See [independent registry receipt](https://github.com/ryancinsight/tyche/actions/runs/47751499471/job/146406492767).

The regression invokes the actual MVCT quantum-noise production mapping; expected values independently evaluated using integer Mix13, named domains and Box-Muller plus photon-count log mapping. Raw words are unchanged when attempt=0. The global stream version must be 2; bounded retries differ elsewhere. Stream 1 is not a compatible replay identifier; retain the historical provider for old runs or explicitly regenerate under stream 2. No change to product physics or production logic.

Registry-dependent candidate `ff944e9b2e8c376ab8067948dce5d747c3a3ca7b` passed [locked native tests](https://github.com/ryancinsight/helios/actions/runs/47752226043/job/146407469798): 342/342, including four independent quantum-noise readings; 10 skipped. The lock was accepted by native locked CI. This documentation update requires fresh exact-head checks before merging; no product publication is implied.
