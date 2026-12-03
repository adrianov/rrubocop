RSpec.describe Article do
  subject(:article) { Article.new(author: nil) }

  it 'x' do
    expect(article.description).to include('unknown')
  end
end
