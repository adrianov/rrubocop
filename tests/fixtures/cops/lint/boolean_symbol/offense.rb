y = :true
    ^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `true`.
y = :false
    ^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `false`.
[:true]
 ^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `true`.
{ true: :false }
  ^^^^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `true`.
        ^^^^^^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `false`.
z = :"true"
    ^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `true`.
w = [:true, :false]
     ^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `true`.
            ^^^^^^ Lint/BooleanSymbol: Symbol with a boolean name - you probably meant to use `false`.
