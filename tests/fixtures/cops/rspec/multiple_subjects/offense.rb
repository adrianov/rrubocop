describe Foo do
  subject(:user) { User.new }
  ^^^^^^^ RSpec/MultipleSubjects: Do not set more than one subject per example group.
  subject(:post) { Post.new }
end