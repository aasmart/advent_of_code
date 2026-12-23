# Some mistakes

- `.entry()` has an insert or default functionality...

## Part 2

- implictly assumed that the input would be such that some variable
  could be directly solved for at all times (by solve for, I mean all of its dependencies
  are solved). This was simply not true, and I never really challenged this.

  I also spent a long time thinking my code had a bug, but rather it was a conceptual error,
  and I did not spend enough time trying to consider edge case tests versus mindlessly
  staring at the code
- don't try to "shadow" nodes to keep a topo sort
- given a set of constraints on variables, consider a numeric solver
- My initial algorithm solved for Ax + b = 0, but at the end, I didn't move b over to the other side
  before solving for x. This led to numbers being negated. I resolved this by seeding the constraints
  with just Ax = b (in other words, I just left the free constants on the rhs of the equation)
