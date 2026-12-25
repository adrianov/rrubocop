x.to_a || fallback
       ^^^^^^^^^^^ Lint/UselessOr: `fallback` will never evaluate because `x.to_a` always returns a truthy value.
x.to_s or fallback
       ^^^^^^^^^^^ Lint/UselessOr: `fallback` will never evaluate because `x.to_s` always returns a truthy value.
x.to_a || fallback || other_fallback
       ^^^^^^^^^^^ Lint/UselessOr: `fallback` will never evaluate because `x.to_a` always returns a truthy value.
foo || x.to_i || fallback
              ^^^^^^^^^^^ Lint/UselessOr: `fallback` will never evaluate because `x.to_i` always returns a truthy value.
(foo || x.to_h) || fallback
                ^^^^^^^^^^^ Lint/UselessOr: `fallback` will never evaluate because `x.to_h` always returns a truthy value.
x.inspect || fallback
          ^^^^^^^^^^^^ Lint/UselessOr: `fallback` will never evaluate because `x.inspect` always returns a truthy value.
