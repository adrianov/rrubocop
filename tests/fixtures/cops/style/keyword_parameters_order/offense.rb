def some_method(first: false, second:, third: 10)
                ^^^^^^^^^^^^^ Style/KeywordParametersOrder: Place optional keyword parameters at the end of the parameters list.
  second
end

do_something do |first: false, second:, third: 10|
                 ^^^^^^^^^^^^^ Style/KeywordParametersOrder: Place optional keyword parameters at the end of the parameters list.
  second
end

def bad(a: 1, b: 2, c:, d: 3)
        ^^^^ Style/KeywordParametersOrder: Place optional keyword parameters at the end of the parameters list.
              ^^^^ Style/KeywordParametersOrder: Place optional keyword parameters at the end of the parameters list.
  [a, b, c, d]
end
