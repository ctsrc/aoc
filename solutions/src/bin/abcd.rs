/*
 * Copyright (c) 2020 Erik Nordstrøm <erik@nordstroem.no>
 *
 * Permission to use, copy, modify, and/or distribute this software for any
 * purpose with or without fee is hereby granted, provided that the above
 * copyright notice and this permission notice appear in all copies.
 *
 * THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
 * WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
 * ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
 * WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
 * ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
 * OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
 */

/// Iterate over permutations using non-recursive variant of Heap's algorithm.
///
/// See: [https://en.wikipedia.org/wiki/Heap%27s_algorithm](https://en.wikipedia.org/wiki/Heap%27s_algorithm)
pub struct PermutationsIterator<T: Copy>
{
  next_permutation: [T; NUM_ELEMS_IN_A_PERMUTATION],
  c: [usize; NUM_ELEMS_IN_A_PERMUTATION],
  i: usize,
}

const NUM_ELEMS_IN_A_PERMUTATION: usize = 4;

impl<T: Copy> PermutationsIterator<T>
{
  pub fn new (initial_permutation: [T; NUM_ELEMS_IN_A_PERMUTATION]) -> Self
  {
    Self
    {
      next_permutation: initial_permutation,
      c: [0; NUM_ELEMS_IN_A_PERMUTATION],
      i: 0,
    }
  }
}

impl<T: Copy> std::iter::Iterator for PermutationsIterator<T>
{
  type Item = ([T; NUM_ELEMS_IN_A_PERMUTATION], usize, usize);

  fn next (&mut self) -> Option<Self::Item>
  {
    let curr = self.next_permutation;

    while self.i < NUM_ELEMS_IN_A_PERMUTATION
    {
      if self.c[self.i] < self.i
      {
        let (a, b) =
          if self.i % 2 == 0 { (             0, self.i) }
          else               { (self.c[self.i], self.i) };
        self.next_permutation.swap(a, b);

        self.c[self.i] += 1;
        self.i = 0;

        return Some((curr, a, b));
      }
      else
      {
        self.c[self.i] = 0;
        self.i += 1;
      }
    }

    if self.i == NUM_ELEMS_IN_A_PERMUTATION
    {
      println!("self.i == {}", NUM_ELEMS_IN_A_PERMUTATION);
      self.i += 1;
      Some((curr, 0, 0))
    }
    else
    {
      println!("End");
      None
    }
  }
}

fn main ()
{
  let permutations_iterator = PermutationsIterator::new(["A", "B", "C", "D"]);

  for (i, (curr_phase_settings, a,b)) in permutations_iterator.enumerate()
  {
    println!("            {:?}",  curr_phase_settings);
    println!("            (#{})", i + 1);
    println!("#{} <-> #{}", a + 1, b + 1);
  }
}
