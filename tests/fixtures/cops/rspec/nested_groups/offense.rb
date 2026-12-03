describe Foo do
  context 'a' do
    context 'b' do
      context 'c' do
      ^^^^^^^ RSpec/NestedGroups: Maximum example group nesting exceeded [4/3].
      end
    end
  end
end
