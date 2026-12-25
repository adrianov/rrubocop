"text".to_s
       ^^^ Lint/RedundantTypeConversion: Redundant `to_s` detected.
:sym.to_sym
     ^^^^^ Lint/RedundantTypeConversion: Redundant `to_sym` detected.
42.to_i
   ^^^ Lint/RedundantTypeConversion: Redundant `to_i` detected.
8.5.to_f
    ^^^ Lint/RedundantTypeConversion: Redundant `to_f` detected.
[].to_a
   ^^^ Lint/RedundantTypeConversion: Redundant `to_a` detected.
{}.to_h
   ^^^ Lint/RedundantTypeConversion: Redundant `to_h` detected.
Set.new.to_set
        ^^^^^^ Lint/RedundantTypeConversion: Redundant `to_set` detected.
Integer(var).to_i
             ^^^ Lint/RedundantTypeConversion: Redundant `to_i` detected.
String(x).to_s
          ^^^ Lint/RedundantTypeConversion: Redundant `to_s` detected.
Array.new.to_a
          ^^^ Lint/RedundantTypeConversion: Redundant `to_a` detected.
Hash[x].to_h
        ^^^^ Lint/RedundantTypeConversion: Redundant `to_h` detected.
Array(x).to_a
         ^^^ Lint/RedundantTypeConversion: Redundant `to_a` detected.
foo.to_s.to_s
         ^^^ Lint/RedundantTypeConversion: Redundant `to_s` detected.
foo.inspect.to_s
            ^^^ Lint/RedundantTypeConversion: Redundant `to_s` detected.
foo.to_json.to_s
            ^^^ Lint/RedundantTypeConversion: Redundant `to_s` detected.
"text"&.to_s
        ^^^ Lint/RedundantTypeConversion: Redundant `to_s` detected.
