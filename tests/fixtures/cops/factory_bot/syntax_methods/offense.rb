describe Foo do
  let(:bar) { FactoryBot.create(:bar) }
              ^^^^^^^^^^^^^^^^^ FactoryBot/SyntaxMethods: Use `create` from `FactoryBot::Syntax::Methods`.
end

RSpec.describe Foo do
  let(:bar) { ::FactoryBot.build(:bar) }
              ^^^^^^^^^^^^^^^^^^ FactoryBot/SyntaxMethods: Use `build` from `FactoryBot::Syntax::Methods`.
end
