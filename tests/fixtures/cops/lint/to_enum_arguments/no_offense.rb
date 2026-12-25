# frozen_string_literal: true

def m2(x, y = 1)
  to_enum(:m2, x, y)
end
def m3(x, *args, z:, **opts)
  to_enum(:m3, x, *args, z: z, **opts)
end
def m6(x)
  enum_for(:m6, x)
end
