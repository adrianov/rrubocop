RSpec.describe Article do
  subject(:article) { Article.new(author: nil) }

  it 'x' do
    expect(article.description).to include('unknown')
  end

  # Local shadows subject name — not a subject stub.
  it 'y' do
    article = Article.new
    allow(article).to receive_messages(author: nil)
  end
end
