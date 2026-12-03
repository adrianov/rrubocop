class Book < ApplicationRecord
  before_save :upcase_title

  def upcase_title
    self.title = title.upcase!
  end

  def save
    do_something
  end
end

class Book
  def save
    super
  end
end
