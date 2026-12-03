RSpec.describe Foo do
  let(:foo) { 1 }
  let(:bar) { 2 }
  subject { :x }
  let!(:baz) { 3 }
  ^^^^^^^^^^ RSpec/ScatteredLet: Group all let/let! blocks in the example group together.
end
