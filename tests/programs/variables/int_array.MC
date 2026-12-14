include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int nums[3] = {10 , 20 , 30};
    printer::intiger(nums[0]);
    int s = nums[1] + nums[2];
    printer::intiger(s);
    nums[1] = 5;
    printer::intiger(nums[1]);
}
# expect: 10
# expect: 50
# expect: 5
