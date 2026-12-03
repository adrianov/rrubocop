RSpec.describe Foo do
  before do
    a
    b
  end
  around { |ex| ex.run }
end
