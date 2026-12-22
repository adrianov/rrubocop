FactoryBot.create(:bar)

RSpec.describe Foo do
  let(:bar) { create(:bar) }
end
