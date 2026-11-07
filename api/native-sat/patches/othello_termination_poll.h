/* Upstream 4.0.4 stores the callback but never polls it. This generated-copy
 * adaptation makes the public termination contract work at existing safe points. */
if (solver->termination.terminate &&
    solver->termination.terminate((void *) solver->termination.state))
  solver->termination.flagged = ~(uint64_t) 0;
