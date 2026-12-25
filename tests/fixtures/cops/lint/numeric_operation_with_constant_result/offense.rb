foo * 0
^^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
bar / bar
^^^^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
baz ** 0
^^^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
q = 5
q *= 0
^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
r /= r
^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
s **= 0
^^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
size / size
^^^^^^^^^^^ Lint/NumericOperationWithConstantResult: Numeric operation with a constant result detected.
