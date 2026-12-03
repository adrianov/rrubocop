has_many :comments, dependent: :destroy
has_one :profile, dependent: :nullify
has_many :comments, through: :posts
