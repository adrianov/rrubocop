values.reduce { |a, b| a + b }
values.reduce { |a, b, c| a + b }
values.reduce { |*x| x }
values.reduce { |a, b| a }
values.reduce { |(a, b), c| a + b + c }
values.reduce { |a = 1, b = 2| a + b }
values.reduce { _1 + _2 }
values.reduce { _2 }
values.min { |a, b| a <=> b }
reduce { }
reduce { _1 }
values.each { |a| a }
values.sort_by { |a| a }
values.max { |a, b| a }
