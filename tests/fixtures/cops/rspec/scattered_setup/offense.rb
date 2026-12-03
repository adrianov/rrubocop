RSpec.describe Foo do
  before { a }
  before { b }
  ^^^^^^ RSpec/ScatteredSetup: Do not define multiple `before` hooks in the same example group (also defined on line 2).
end
