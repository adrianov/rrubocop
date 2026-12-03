create_list :user, 3
3.times { |n| create :user, age: n }
3.times { create :user, age: rand }
