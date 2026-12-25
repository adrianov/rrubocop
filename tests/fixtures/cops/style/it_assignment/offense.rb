foo { it = 5 }
      ^^ Style/ItAssignment: `it` is the default block parameter; consider another name.

foo { |bar| it = bar }
            ^^ Style/ItAssignment: `it` is the default block parameter; consider another name.

foo { it = _2 }
      ^^ Style/ItAssignment: `it` is the default block parameter; consider another name.

foo do
  it = 5
  ^^ Style/ItAssignment: `it` is the default block parameter; consider another name.
end

foo { it += 5 }
      ^^ Style/ItAssignment: `it` is the default block parameter; consider another name.

-> { it = 5 }
     ^^ Style/ItAssignment: `it` is the default block parameter; consider another name.
