# rrubocop-filename: app/models/clean_post.rb
class CleanPost < ApplicationRecord
  def safe_errors
    errors.add(:name, 'msg')
    errors.delete(:name)
    errors.attribute_names.include?(:attr)
    errors.messages
    errors.details
    errors[:name].present?
    self.errors.objects
  end
end
