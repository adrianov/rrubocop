words = %w[a %i[b c]]
        ^^^^^^^^^^^^^ Lint/NestedPercentLiteral: Within percent literals, nested percent literals do not function and may be unwanted in the result.
%i[x %w[y]]
^^^^^^^^^^^ Lint/NestedPercentLiteral: Within percent literals, nested percent literals do not function and may be unwanted in the result.
mixed = %W(a #{b} %i[c d])
        ^^^^^^^^^^^^^^^^^ Lint/NestedPercentLiteral: Within percent literals, nested percent literals do not function and may be unwanted in the result.
