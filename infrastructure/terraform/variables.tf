variable "aws_region" {
  description = "AWS region containing the infrastructure."
  type        = string
}

variable "instance_name" {
  description = "Name tag of the existing EC2 instance."
  type        = string
}