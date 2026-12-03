RSpec.describe Article do
  subject(:article) { Article.new }

  it 'x' do
    allow(article).to receive(:author)
    ^^^^^^^^^^^^^^^ RSpec/SubjectStub: Do not stub methods of the object under test.
  end
end
