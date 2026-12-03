obj.has_and_belongs_to_many :groups
has_many :groups, through: :user_groups
