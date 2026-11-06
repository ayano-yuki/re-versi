#include "internal.h"

/* These counters are part of the pinned 4.0.4 implementation. */
uint64_t othello_sat_conflicts(kissat *solver) {
  return solver->statistics.conflicts;
}

uint64_t othello_sat_decisions(kissat *solver) {
  return solver->statistics.decisions;
}
