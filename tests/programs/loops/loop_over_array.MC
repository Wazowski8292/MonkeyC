include std/Output.MC;

fn main() {
    std/Output::Print printer;
    int nums[3] = {10 , 20 , 30};
    int sum = 0;
    for(int i = 0, i < 3, i += 1) {
        sum += nums[i];
    }
    printer::intiger(sum);
}
# expect: 60
