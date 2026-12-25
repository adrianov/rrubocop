# frozen_string_literal: true

def m(a, b)
  super(a, b)
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end

def m(*args, **opts)
  super(*args, **opts)
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end

def m(*)
  super(*)
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end

def m(**)
  super(**)
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end

def m(*args, **opts, &blk)
  super(*args, **opts, &blk)
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end

def m(a, b)
  super(a, b) { }
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end

def m(a, b, &blk)
  super(a, b) { }
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when all positional and keyword arguments are forwarded.
end

def m(...)
  super(...)
  ^ Style/SuperArguments: Call `super` without arguments and parentheses when the signature is identical.
end
