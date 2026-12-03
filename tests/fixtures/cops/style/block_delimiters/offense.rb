items.each do |item| item / 5 end
           ^^ Style/BlockDelimiters: Prefer `{...}` over `do...end` for single-line blocks.

things.map { |thing|
           ^ Style/BlockDelimiters: Avoid using `{...}` for multi-line blocks.
  thing
}
