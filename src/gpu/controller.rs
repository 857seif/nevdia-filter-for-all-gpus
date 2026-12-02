pub trait VibranceController: Send {
    fn adapter_name(&self) -> &str;
    fn max_vibrance(&self) -> i32;
    fn unlimited_max(&self) -> i32;
    fn remove_limits(&self) -> bool;
    fn set_remove_limits(&mut self, value: bool);
    fn get_vibrance(&self) -> Result<i32, String>;
    fn set_vibrance(&mut self, percent: i32) -> Result<(), String>;
}
