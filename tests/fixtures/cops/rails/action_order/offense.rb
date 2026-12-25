# rrubocop-filename: app/controllers/things_controller.rb
class ThingsController < ApplicationController
  def index; end
  def destroy; end
  def show; end
  ^^^^^^^^^^^^^ Rails/ActionOrder: Action `show` should appear before `destroy`.
  private

  def update; end
  public

  def edit; end
  ^^^^^^^^^^^^^ Rails/ActionOrder: Action `edit` should appear before `update`.
end
