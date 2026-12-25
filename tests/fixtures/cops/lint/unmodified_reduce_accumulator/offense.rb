(1..4).reduce(0) do |acc, el|
  el
  ^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
end
values.reduce({}) do |acc, el|
  acc[el] = true
  el
  ^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
end
%w(a b c).reduce({}) do |acc, letter|
  acc[foo]
  ^^^^^^^^ Lint/UnmodifiedReduceAccumulator: Do not return an element of the accumulator in `reduce`.
end
%w(a b c).reduce({}) do |acc, letter|
  acc[foo] = bar
  ^^^^^^^^^^^^^^ Lint/UnmodifiedReduceAccumulator: Do not return an element of the accumulator in `reduce`.
end
(1..4).reduce(0) do |acc, el|
  el + 2
  ^^^^^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
end
(1..4).reduce(0) do |acc, el|
  next el if el.even?
       ^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
  acc += 1
end
values.inject do |acc, el|
  el
  ^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `inject`.
end
(1..4).reduce(0) do |acc, el|
  "#{el}"
  ^^^^^^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
end
(1..4).reduce(0) do |acc, el|
  <<~RESULT
  ^^^^^^^^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
    #{el}
  RESULT
end
(1..4).reduce(0) { _2 }
                   ^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `_1` will be modified by `reduce`.
(1..4).each_with_index.reduce([]) do |acc, (el, index)|
  acc[el] = method(index)
  el
  ^^ Lint/UnmodifiedReduceAccumulator: Ensure the accumulator `acc` will be modified by `reduce`.
end
