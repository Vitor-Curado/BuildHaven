output "instance_id" {
  description = "ID of the managed EC2 instance."
  value       = aws_instance.app.id
}